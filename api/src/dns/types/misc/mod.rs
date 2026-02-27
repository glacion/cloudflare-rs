use crate::dns::types::*;

    ///`DnsAnalyticsApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/dns-analytics_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dns-analytics_messages"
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
    pub struct DnsAnalyticsApiResponseCommon {
        pub errors: DnsAnalyticsMessages,
        pub messages: DnsAnalyticsMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsAnalyticsApiResponseCommon {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsApiResponseCommon {
            Default::default()
        }
    }

    ///`DnsAnalyticsApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/dns-analytics_messages"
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
    ///          "$ref": "#/components/schemas/dns-analytics_messages"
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
    pub struct DnsAnalyticsApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DnsAnalyticsApiResponseCommonFailureErrorsItem>,
        pub messages: DnsAnalyticsMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsAnalyticsApiResponseCommonFailure {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DnsAnalyticsApiResponseCommonFailureErrorsItem`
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
    pub struct DnsAnalyticsApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsAnalyticsApiResponseCommonFailureErrorsItemSource>,
    }

    impl DnsAnalyticsApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DnsAnalyticsApiResponseCommonFailureErrorsItemSource`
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
    pub struct DnsAnalyticsApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsAnalyticsApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsAnalyticsApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DnsAnalyticsApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-analytics_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsAnalyticsApiResponseSingle(pub DnsAnalyticsApiResponseCommon);

    impl ::std::ops::Deref for DnsAnalyticsApiResponseSingle {
        type Target = DnsAnalyticsApiResponseCommon;
        fn deref(&self) -> &DnsAnalyticsApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsApiResponseSingle> for DnsAnalyticsApiResponseCommon {
        fn from(value: DnsAnalyticsApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsApiResponseCommon> for DnsAnalyticsApiResponseSingle {
        fn from(value: DnsAnalyticsApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///Array with one row per combination of dimension values.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Array with one row per combination of dimension
    /// values.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "required": [
    ///      "dimensions"
    ///    ],
    ///    "properties": {
    ///      "dimensions": {
    ///        "description": "Array of dimension values, representing the
    /// combination of dimension values corresponding to this row.",
    ///        "type": "array",
    ///        "items": {
    ///          "description": "Dimension value.",
    ///          "examples": [
    ///            "NODATA"
    ///          ],
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsAnalyticsData(pub ::std::vec::Vec<DnsAnalyticsDataItem>);

    impl ::std::ops::Deref for DnsAnalyticsData {
        type Target = ::std::vec::Vec<DnsAnalyticsDataItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsAnalyticsDataItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsData> for ::std::vec::Vec<DnsAnalyticsDataItem> {
        fn from(value: DnsAnalyticsData) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsAnalyticsDataItem>> for DnsAnalyticsData {
        fn from(value: ::std::vec::Vec<DnsAnalyticsDataItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsAnalyticsDataItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dimensions"
    ///  ],
    ///  "properties": {
    ///    "dimensions": {
    ///      "description": "Array of dimension values, representing the
    /// combination of dimension values corresponding to this row.",
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Dimension value.",
    ///        "examples": [
    ///          "NODATA"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsAnalyticsDataItem {
        ///Array of dimension values, representing the combination of dimension
        /// values corresponding to this row.
        pub dimensions: ::std::vec::Vec<::std::string::String>,
    }

    impl DnsAnalyticsDataItem {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsDataItem {
            Default::default()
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
    pub struct DnsAnalyticsIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsAnalyticsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsIdentifier> for ::std::string::String {
        fn from(value: DnsAnalyticsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsAnalyticsIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsAnalyticsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsAnalyticsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsAnalyticsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsAnalyticsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Limit number of returned metrics.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Limit number of returned metrics.",
    ///  "examples": [
    ///    100
    ///  ],
    ///  "type": "integer"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsAnalyticsLimit(pub i64);

    impl ::std::ops::Deref for DnsAnalyticsLimit {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsLimit> for i64 {
        fn from(value: DnsAnalyticsLimit) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for DnsAnalyticsLimit {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsAnalyticsLimit {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsAnalyticsLimit {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsAnalyticsLimit {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsAnalyticsLimit {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsAnalyticsMessages`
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
    pub struct DnsAnalyticsMessages(pub ::std::vec::Vec<DnsAnalyticsMessagesItem>);

    impl ::std::ops::Deref for DnsAnalyticsMessages {
        type Target = ::std::vec::Vec<DnsAnalyticsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsAnalyticsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsMessages> for ::std::vec::Vec<DnsAnalyticsMessagesItem> {
        fn from(value: DnsAnalyticsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsAnalyticsMessagesItem>> for DnsAnalyticsMessages {
        fn from(value: ::std::vec::Vec<DnsAnalyticsMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsAnalyticsMessagesItem`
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
    pub struct DnsAnalyticsMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsAnalyticsMessagesItemSource>,
    }

    impl DnsAnalyticsMessagesItem {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsMessagesItem {
            Default::default()
        }
    }

    ///`DnsAnalyticsMessagesItemSource`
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
    pub struct DnsAnalyticsMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsAnalyticsMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsAnalyticsMessagesItemSource {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsMessagesItemSource {
            Default::default()
        }
    }

    ///`DnsAnalyticsQuery`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dimensions",
    ///    "limit",
    ///    "metrics",
    ///    "since",
    ///    "until"
    ///  ],
    ///  "properties": {
    ///    "dimensions": {
    ///      "description": "Array of dimension names.",
    ///      "examples": [
    ///        [
    ///          "responseCode",
    ///          "queryName"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Dimension name.",
    ///        "examples": [
    ///          "responseCode"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "filters": {
    ///      "$ref": "#/components/schemas/dns-analytics_filters"
    ///    },
    ///    "limit": {
    ///      "$ref": "#/components/schemas/dns-analytics_limit"
    ///    },
    ///    "metrics": {
    ///      "description": "Array of metric names.",
    ///      "examples": [
    ///        [
    ///          "queryCount",
    ///          "responseTimeAvg"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Metric name.",
    ///        "examples": [
    ///          "queries"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "since": {
    ///      "$ref": "#/components/schemas/dns-analytics_since"
    ///    },
    ///    "sort": {
    ///      "description": "Array of dimensions to sort by, where each
    /// dimension may be prefixed by - (descending) or + (ascending).",
    ///      "examples": [
    ///        [
    ///          "+responseCode",
    ///          "-queryName"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Dimension name (may be prefixed by - (descending)
    /// or + (ascending).",
    ///        "examples": [
    ///          "+responseCode"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "until": {
    ///      "$ref": "#/components/schemas/dns-analytics_until"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsAnalyticsQuery {
        ///Array of dimension names.
        pub dimensions: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filters: ::std::option::Option<DnsAnalyticsFilters>,
        pub limit: DnsAnalyticsLimit,
        ///Array of metric names.
        pub metrics: ::std::vec::Vec<::std::string::String>,
        pub since: DnsAnalyticsSince,
        ///Array of dimensions to sort by, where each dimension may be prefixed
        /// by - (descending) or + (ascending).
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub sort: ::std::vec::Vec<::std::string::String>,
        pub until: DnsAnalyticsUntil,
    }

    impl DnsAnalyticsQuery {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsQuery {
            Default::default()
        }
    }

    ///`DnsAnalyticsReport`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-analytics_result"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "data"
    ///      ],
    ///      "properties": {
    ///        "data": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "metrics"
    ///            ],
    ///            "properties": {
    ///              "metrics": {
    ///                "description": "Array with one item per requested metric.
    /// Each item is a single value.",
    ///                "type": "array",
    ///                "items": {
    ///                  "description": "Nominal metric value.",
    ///                  "type": "number"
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
    pub struct DnsAnalyticsReport {
        pub data: ::std::vec::Vec<DnsAnalyticsReportDataItem>,
        pub data_lag: f64,
        ///Maximum results for each metric (object mapping metric names to
        /// values). Currently always an empty object.
        pub max: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Minimum results for each metric (object mapping metric names to
        /// values). Currently always an empty object.
        pub min: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        pub query: DnsAnalyticsQuery,
        pub rows: f64,
        ///Total results for metrics across all data (object mapping metric
        /// names to values).
        pub totals: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl DnsAnalyticsReport {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsReport {
            Default::default()
        }
    }

    ///`DnsAnalyticsReportBytime`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-analytics_result"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "data",
    ///        "query",
    ///        "time_intervals"
    ///      ],
    ///      "properties": {
    ///        "data": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "metrics"
    ///            ],
    ///            "properties": {
    ///              "metrics": {
    ///                "description": "Array with one item per requested metric.
    /// Each item is an array of values, broken down by time interval.",
    ///                "type": "array",
    ///                "items": {
    ///                  "description": "Nominal metric values, broken down by
    /// time interval.",
    ///                  "type": "array",
    ///                  "items": {
    ///                    "description": "Nominal metric value.",
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "query": {
    ///          "type": "object",
    ///          "required": [
    ///            "time_delta"
    ///          ],
    ///          "properties": {
    ///            "time_delta": {
    ///              "$ref": "#/components/schemas/dns-analytics_time_delta"
    ///            }
    ///          }
    ///        },
    ///        "time_intervals": {
    ///          "description": "Array of time intervals in the response data.
    /// Each interval is represented as an array containing two values: the
    /// start time, and the end time.\n",
    ///          "type": "array",
    ///          "items": {
    ///            "description": "Array with exactly two items, representing
    /// the start and end time (respectively) of this time interval.",
    ///            "type": "array",
    ///            "items": {
    ///              "description": "Time value.",
    ///              "examples": [
    ///                "2023-11-11T12:00:00Z"
    ///              ],
    ///              "type": "string",
    ///              "format": "date-time"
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
    pub struct DnsAnalyticsReportBytime {
        pub data: ::std::vec::Vec<DnsAnalyticsReportBytimeDataItem>,
        pub data_lag: f64,
        ///Maximum results for each metric (object mapping metric names to
        /// values). Currently always an empty object.
        pub max: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Minimum results for each metric (object mapping metric names to
        /// values). Currently always an empty object.
        pub min: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        pub query: DnsAnalyticsReportBytimeQuery,
        pub rows: f64,
        ///Array of time intervals in the response data. Each interval is
        /// represented as an array containing two values: the start time, and
        /// the end time.
        pub time_intervals:
            ::std::vec::Vec<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        ///Total results for metrics across all data (object mapping metric
        /// names to values).
        pub totals: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl DnsAnalyticsReportBytime {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsReportBytime {
            Default::default()
        }
    }

    ///`DnsAnalyticsReportBytimeDataItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dimensions",
    ///    "metrics"
    ///  ],
    ///  "properties": {
    ///    "dimensions": {
    ///      "description": "Array of dimension values, representing the
    /// combination of dimension values corresponding to this row.",
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Dimension value.",
    ///        "examples": [
    ///          "NODATA"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "metrics": {
    ///      "description": "Array with one item per requested metric. Each item
    /// is an array of values, broken down by time interval.",
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Nominal metric values, broken down by time
    /// interval.",
    ///        "type": "array",
    ///        "items": {
    ///          "description": "Nominal metric value.",
    ///          "type": "number"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsAnalyticsReportBytimeDataItem {
        ///Array of dimension values, representing the combination of dimension
        /// values corresponding to this row.
        pub dimensions: ::std::vec::Vec<::std::string::String>,
        ///Array with one item per requested metric. Each item is an array of
        /// values, broken down by time interval.
        pub metrics: ::std::vec::Vec<::std::vec::Vec<f64>>,
    }

    impl DnsAnalyticsReportBytimeDataItem {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsReportBytimeDataItem {
            Default::default()
        }
    }

    ///`DnsAnalyticsReportBytimeQuery`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dimensions",
    ///    "limit",
    ///    "metrics",
    ///    "since",
    ///    "time_delta",
    ///    "until"
    ///  ],
    ///  "properties": {
    ///    "dimensions": {
    ///      "description": "Array of dimension names.",
    ///      "examples": [
    ///        [
    ///          "responseCode",
    ///          "queryName"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Dimension name.",
    ///        "examples": [
    ///          "responseCode"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "filters": {
    ///      "$ref": "#/components/schemas/dns-analytics_filters"
    ///    },
    ///    "limit": {
    ///      "$ref": "#/components/schemas/dns-analytics_limit"
    ///    },
    ///    "metrics": {
    ///      "description": "Array of metric names.",
    ///      "examples": [
    ///        [
    ///          "queryCount",
    ///          "responseTimeAvg"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Metric name.",
    ///        "examples": [
    ///          "queries"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "since": {
    ///      "$ref": "#/components/schemas/dns-analytics_since"
    ///    },
    ///    "sort": {
    ///      "description": "Array of dimensions to sort by, where each
    /// dimension may be prefixed by - (descending) or + (ascending).",
    ///      "examples": [
    ///        [
    ///          "+responseCode",
    ///          "-queryName"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Dimension name (may be prefixed by - (descending)
    /// or + (ascending).",
    ///        "examples": [
    ///          "+responseCode"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "time_delta": {
    ///      "$ref": "#/components/schemas/dns-analytics_time_delta"
    ///    },
    ///    "until": {
    ///      "$ref": "#/components/schemas/dns-analytics_until"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsAnalyticsReportBytimeQuery {
        ///Array of dimension names.
        pub dimensions: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filters: ::std::option::Option<DnsAnalyticsFilters>,
        pub limit: DnsAnalyticsLimit,
        ///Array of metric names.
        pub metrics: ::std::vec::Vec<::std::string::String>,
        pub since: DnsAnalyticsSince,
        ///Array of dimensions to sort by, where each dimension may be prefixed
        /// by - (descending) or + (ascending).
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub sort: ::std::vec::Vec<::std::string::String>,
        pub time_delta: DnsAnalyticsTimeDelta,
        pub until: DnsAnalyticsUntil,
    }

    impl DnsAnalyticsReportBytimeQuery {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsReportBytimeQuery {
            Default::default()
        }
    }

    ///`DnsAnalyticsReportDataItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dimensions",
    ///    "metrics"
    ///  ],
    ///  "properties": {
    ///    "dimensions": {
    ///      "description": "Array of dimension values, representing the
    /// combination of dimension values corresponding to this row.",
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Dimension value.",
    ///        "examples": [
    ///          "NODATA"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    },
    ///    "metrics": {
    ///      "description": "Array with one item per requested metric. Each item
    /// is a single value.",
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Nominal metric value.",
    ///        "type": "number"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsAnalyticsReportDataItem {
        ///Array of dimension values, representing the combination of dimension
        /// values corresponding to this row.
        pub dimensions: ::std::vec::Vec<::std::string::String>,
        ///Array with one item per requested metric. Each item is a single
        /// value.
        pub metrics: ::std::vec::Vec<f64>,
    }

    impl DnsAnalyticsReportDataItem {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsReportDataItem {
            Default::default()
        }
    }

    ///`DnsAnalyticsResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "data_lag",
    ///    "max",
    ///    "min",
    ///    "query",
    ///    "rows",
    ///    "totals"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/dns-analytics_data"
    ///    },
    ///    "data_lag": {
    ///      "description": "Number of seconds between current time and last
    /// processed event, in another words how many seconds of data could be
    /// missing.",
    ///      "examples": [
    ///        60
    ///      ],
    ///      "type": "number",
    ///      "minimum": 0.0
    ///    },
    ///    "max": {
    ///      "description": "Maximum results for each metric (object mapping
    /// metric names to values). Currently always an empty object.",
    ///      "type": "object"
    ///    },
    ///    "min": {
    ///      "description": "Minimum results for each metric (object mapping
    /// metric names to values). Currently always an empty object.",
    ///      "type": "object"
    ///    },
    ///    "query": {
    ///      "$ref": "#/components/schemas/dns-analytics_query"
    ///    },
    ///    "rows": {
    ///      "description": "Total number of rows in the result.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "minimum": 0.0
    ///    },
    ///    "totals": {
    ///      "description": "Total results for metrics across all data (object
    /// mapping metric names to values).",
    ///      "type": "object"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsAnalyticsResult {
        pub data: DnsAnalyticsData,
        pub data_lag: f64,
        ///Maximum results for each metric (object mapping metric names to
        /// values). Currently always an empty object.
        pub max: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Minimum results for each metric (object mapping metric names to
        /// values). Currently always an empty object.
        pub min: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        pub query: DnsAnalyticsQuery,
        pub rows: f64,
        ///Total results for metrics across all data (object mapping metric
        /// names to values).
        pub totals: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl DnsAnalyticsResult {
        pub fn builder() -> crate::dns::builder::DnsAnalyticsResult {
            Default::default()
        }
    }

    ///Start date and time of requesting data period in ISO 8601 format.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Start date and time of requesting data period in ISO
    /// 8601 format.",
    ///  "examples": [
    ///    "2023-11-11T12:00:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsAnalyticsSince(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for DnsAnalyticsSince {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsSince> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: DnsAnalyticsSince) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for DnsAnalyticsSince {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsAnalyticsSince {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsAnalyticsSince {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsAnalyticsSince {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsAnalyticsSince {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///End date and time of requesting data period in ISO 8601 format.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "End date and time of requesting data period in ISO 8601
    /// format.",
    ///  "examples": [
    ///    "2023-11-11T13:00:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsAnalyticsUntil(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for DnsAnalyticsUntil {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsAnalyticsUntil> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: DnsAnalyticsUntil) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for DnsAnalyticsUntil {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsAnalyticsUntil {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsAnalyticsUntil {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsAnalyticsUntil {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsAnalyticsUntil {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsCustomNameserversAcnsResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref":
    /// "#/components/schemas/dns-custom-nameservers_CustomNS"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversAcnsResponseCollection {
        pub errors: DnsCustomNameserversMessages,
        pub messages: DnsCustomNameserversMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<DnsCustomNameserversCustomNs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info:
            ::std::option::Option<DnsCustomNameserversAcnsResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversAcnsResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversAcnsResponseCollection {
            Default::default()
        }
    }

    ///`DnsCustomNameserversAcnsResponseCollectionResultInfo`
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
    pub struct DnsCustomNameserversAcnsResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsCustomNameserversAcnsResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversAcnsResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversAcnsResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsCustomNameserversAcnsResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/dns-custom-nameservers_CustomNS"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversAcnsResponseSingle {
        pub errors: DnsCustomNameserversMessages,
        pub messages: DnsCustomNameserversMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsCustomNameserversCustomNs>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversAcnsResponseSingle {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversAcnsResponseSingle {
            Default::default()
        }
    }

    ///`DnsCustomNameserversApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_api-response-common"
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
    pub struct DnsCustomNameserversApiResponseCollection {
        pub errors: DnsCustomNameserversMessages,
        pub messages: DnsCustomNameserversMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsCustomNameserversApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversApiResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversApiResponseCollection {
            Default::default()
        }
    }

    ///`DnsCustomNameserversApiResponseCollectionResultInfo`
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
    pub struct DnsCustomNameserversApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsCustomNameserversApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversApiResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsCustomNameserversApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/dns-custom-nameservers_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dns-custom-nameservers_messages"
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
    pub struct DnsCustomNameserversApiResponseCommon {
        pub errors: DnsCustomNameserversMessages,
        pub messages: DnsCustomNameserversMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversApiResponseCommon {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversApiResponseCommon {
            Default::default()
        }
    }

    ///`DnsCustomNameserversApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/dns-custom-nameservers_messages"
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
    ///          "$ref": "#/components/schemas/dns-custom-nameservers_messages"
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
    pub struct DnsCustomNameserversApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DnsCustomNameserversApiResponseCommonFailureErrorsItem>,
        pub messages: DnsCustomNameserversMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversApiResponseCommonFailure {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DnsCustomNameserversApiResponseCommonFailureErrorsItem`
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
    pub struct DnsCustomNameserversApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source:
            ::std::option::Option<DnsCustomNameserversApiResponseCommonFailureErrorsItemSource>,
    }

    impl DnsCustomNameserversApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DnsCustomNameserversApiResponseCommonFailureErrorsItemSource`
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
    pub struct DnsCustomNameserversApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsCustomNameserversApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DnsCustomNameserversApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsCustomNameserversApiResponseSingle(pub DnsCustomNameserversApiResponseCommon);

    impl ::std::ops::Deref for DnsCustomNameserversApiResponseSingle {
        type Target = DnsCustomNameserversApiResponseCommon;
        fn deref(&self) -> &DnsCustomNameserversApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DnsCustomNameserversApiResponseSingle>
        for DnsCustomNameserversApiResponseCommon
    {
        fn from(value: DnsCustomNameserversApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsCustomNameserversApiResponseCommon>
        for DnsCustomNameserversApiResponseSingle
    {
        fn from(value: DnsCustomNameserversApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///A single account custom nameserver.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Custom NS",
    ///  "description": "A single account custom nameserver.",
    ///  "type": "object",
    ///  "required": [
    ///    "dns_records",
    ///    "ns_name",
    ///    "status",
    ///    "zone_tag"
    ///  ],
    ///  "properties": {
    ///    "dns_records": {
    ///      "description": "A and AAAA records associated with the
    /// nameserver.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "properties": {
    ///          "type": {
    ///            "description": "DNS record type.",
    ///            "examples": [
    ///              "A"
    ///            ],
    ///            "type": "string",
    ///            "enum": [
    ///              "A",
    ///              "AAAA"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "value": {
    ///            "description": "DNS record contents (an IPv4 or IPv6
    /// address).",
    ///            "examples": [
    ///              "1.1.1.1"
    ///            ],
    ///            "type": "string",
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      },
    ///      "x-stainless-collection-type": "set"
    ///    },
    ///    "ns_name": {
    ///      "$ref": "#/components/schemas/dns-custom-nameservers_ns_name"
    ///    },
    ///    "ns_set": {
    ///      "$ref": "#/components/schemas/dns-custom-nameservers_ns_set"
    ///    },
    ///    "status": {
    ///      "description": "Verification status of the nameserver.",
    ///      "deprecated": true,
    ///      "examples": [
    ///        "verified"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "moved",
    ///        "pending",
    ///        "verified"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "zone_tag": {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_schemas-identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversCustomNs {
        ///A and AAAA records associated with the nameserver.
        pub dns_records: ::std::vec::Vec<DnsCustomNameserversCustomNsDnsRecordsItem>,
        pub ns_name: DnsCustomNameserversNsName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_set: ::std::option::Option<DnsCustomNameserversNsSet>,
        ///Verification status of the nameserver.
        pub status: DnsCustomNameserversCustomNsStatus,
        pub zone_tag: DnsCustomNameserversSchemasIdentifier,
    }

    impl DnsCustomNameserversCustomNs {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversCustomNs {
            Default::default()
        }
    }

    ///`DnsCustomNameserversCustomNsDnsRecordsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "type": {
    ///      "description": "DNS record type.",
    ///      "examples": [
    ///        "A"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "A",
    ///        "AAAA"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "description": "DNS record contents (an IPv4 or IPv6 address).",
    ///      "examples": [
    ///        "1.1.1.1"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversCustomNsDnsRecordsItem {
        ///DNS record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsCustomNameserversCustomNsDnsRecordsItemType>,
        ///DNS record contents (an IPv4 or IPv6 address).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsCustomNameserversCustomNsDnsRecordsItem {
        fn default() -> Self {
            Self {
                type_: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversCustomNsDnsRecordsItem {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversCustomNsDnsRecordsItem {
            Default::default()
        }
    }

    ///`DnsCustomNameserversCustomNsInput`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Custom NS Input",
    ///  "type": "object",
    ///  "required": [
    ///    "ns_name"
    ///  ],
    ///  "properties": {
    ///    "ns_name": {
    ///      "$ref": "#/components/schemas/dns-custom-nameservers_ns_name"
    ///    },
    ///    "ns_set": {
    ///      "$ref": "#/components/schemas/dns-custom-nameservers_ns_set"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversCustomNsInput {
        pub ns_name: DnsCustomNameserversNsName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_set: ::std::option::Option<DnsCustomNameserversNsSet>,
    }

    impl DnsCustomNameserversCustomNsInput {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversCustomNsInput {
            Default::default()
        }
    }

    ///`DnsCustomNameserversEmptyResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "description": "Unused",
    ///            "type": "string",
    ///            "x-auditable": true
    ///          },
    ///          "maxItems": 0
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversEmptyResponse {
        pub errors: DnsCustomNameserversMessages,
        pub messages: DnsCustomNameserversMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsCustomNameserversEmptyResponseResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversEmptyResponse {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversEmptyResponse {
            Default::default()
        }
    }

    ///`DnsCustomNameserversEmptyResponseResultInfo`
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
    pub struct DnsCustomNameserversEmptyResponseResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsCustomNameserversEmptyResponseResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversEmptyResponseResultInfo {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversEmptyResponseResultInfo {
            Default::default()
        }
    }

    ///`DnsCustomNameserversGetResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_api-response-collection"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-custom-nameservers_zone_metadata"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversGetResponse {
        ///Whether zone uses account-level custom nameservers.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        pub errors: DnsCustomNameserversMessages,
        pub messages: DnsCustomNameserversMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_set: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsCustomNameserversGetResponseResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversGetResponse {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversGetResponse {
            Default::default()
        }
    }

    ///`DnsCustomNameserversGetResponseResultInfo`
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
    pub struct DnsCustomNameserversGetResponseResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsCustomNameserversGetResponseResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversGetResponseResultInfo {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversGetResponseResultInfo {
            Default::default()
        }
    }

    ///Account identifier tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Account identifier tag.",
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
    pub struct DnsCustomNameserversIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsCustomNameserversIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsCustomNameserversIdentifier> for ::std::string::String {
        fn from(value: DnsCustomNameserversIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsCustomNameserversIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsCustomNameserversIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsCustomNameserversIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsCustomNameserversIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsCustomNameserversIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DnsCustomNameserversMessages`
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
    pub struct DnsCustomNameserversMessages(pub ::std::vec::Vec<DnsCustomNameserversMessagesItem>);

    impl ::std::ops::Deref for DnsCustomNameserversMessages {
        type Target = ::std::vec::Vec<DnsCustomNameserversMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsCustomNameserversMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsCustomNameserversMessages>
        for ::std::vec::Vec<DnsCustomNameserversMessagesItem>
    {
        fn from(value: DnsCustomNameserversMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsCustomNameserversMessagesItem>>
        for DnsCustomNameserversMessages
    {
        fn from(value: ::std::vec::Vec<DnsCustomNameserversMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsCustomNameserversMessagesItem`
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
    pub struct DnsCustomNameserversMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsCustomNameserversMessagesItemSource>,
    }

    impl DnsCustomNameserversMessagesItem {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversMessagesItem {
            Default::default()
        }
    }

    ///`DnsCustomNameserversMessagesItemSource`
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
    pub struct DnsCustomNameserversMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsCustomNameserversMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversMessagesItemSource {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversMessagesItemSource {
            Default::default()
        }
    }

    ///`DnsCustomNameserversNsSet`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of the set that this name server belongs
    /// to.",
    ///  "examples": [
    ///    1
    ///  ],
    ///  "type": "number",
    ///  "maximum": 5.0,
    ///  "minimum": 1.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsCustomNameserversNsSet(pub f64);

    impl ::std::ops::Deref for DnsCustomNameserversNsSet {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsCustomNameserversNsSet> for f64 {
        fn from(value: DnsCustomNameserversNsSet) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsCustomNameserversNsSet {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsCustomNameserversNsSet {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsCustomNameserversNsSet {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsCustomNameserversNsSet {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsCustomNameserversNsSet {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsCustomNameserversSchemasEmptyResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-custom-nameservers_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "description": "Unused",
    ///            "type": "string",
    ///            "x-auditable": true
    ///          },
    ///          "maxItems": 0
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversSchemasEmptyResponse {
        pub errors: DnsCustomNameserversMessages,
        pub messages: DnsCustomNameserversMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsCustomNameserversSchemasEmptyResponseResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsCustomNameserversSchemasEmptyResponse {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversSchemasEmptyResponse {
            Default::default()
        }
    }

    ///`DnsCustomNameserversSchemasEmptyResponseResultInfo`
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
    pub struct DnsCustomNameserversSchemasEmptyResponseResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsCustomNameserversSchemasEmptyResponseResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversSchemasEmptyResponseResultInfo {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversSchemasEmptyResponseResultInfo {
            Default::default()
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
    pub struct DnsCustomNameserversSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsCustomNameserversSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsCustomNameserversSchemasIdentifier> for ::std::string::String {
        fn from(value: DnsCustomNameserversSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsCustomNameserversSchemasIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsCustomNameserversSchemasIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsCustomNameserversSchemasIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsCustomNameserversSchemasIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsCustomNameserversSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DnsCustomNameserversZoneMetadata`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Whether zone uses account-level custom
    /// nameservers.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ns_set": {
    ///      "description": "The number of the name server set to assign to the
    /// zone.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 5.0,
    ///      "minimum": 1.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsCustomNameserversZoneMetadata {
        ///Whether zone uses account-level custom nameservers.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_set: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsCustomNameserversZoneMetadata {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                ns_set: Default::default(),
            }
        }
    }

    impl DnsCustomNameserversZoneMetadata {
        pub fn builder() -> crate::dns::builder::DnsCustomNameserversZoneMetadata {
            Default::default()
        }
    }

    ///`DnsFirewallApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_api-response-common"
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
    pub struct DnsFirewallApiResponseCollection {
        pub errors: DnsFirewallMessages,
        pub messages: DnsFirewallMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsFirewallApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsFirewallApiResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsFirewallApiResponseCollection {
            Default::default()
        }
    }

    ///`DnsFirewallApiResponseCollectionResultInfo`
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
    pub struct DnsFirewallApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsFirewallApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsFirewallApiResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsFirewallApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsFirewallApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/dns-firewall_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dns-firewall_messages"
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
    pub struct DnsFirewallApiResponseCommon {
        pub errors: DnsFirewallMessages,
        pub messages: DnsFirewallMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsFirewallApiResponseCommon {
        pub fn builder() -> crate::dns::builder::DnsFirewallApiResponseCommon {
            Default::default()
        }
    }

    ///`DnsFirewallApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/dns-firewall_messages"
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
    ///          "$ref": "#/components/schemas/dns-firewall_messages"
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
    pub struct DnsFirewallApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DnsFirewallApiResponseCommonFailureErrorsItem>,
        pub messages: DnsFirewallMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsFirewallApiResponseCommonFailure {
        pub fn builder() -> crate::dns::builder::DnsFirewallApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DnsFirewallApiResponseCommonFailureErrorsItem`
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
    pub struct DnsFirewallApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsFirewallApiResponseCommonFailureErrorsItemSource>,
    }

    impl DnsFirewallApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dns::builder::DnsFirewallApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DnsFirewallApiResponseCommonFailureErrorsItemSource`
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
    pub struct DnsFirewallApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsFirewallApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsFirewallApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dns::builder::DnsFirewallApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DnsFirewallApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallApiResponseSingle(pub DnsFirewallApiResponseCommon);

    impl ::std::ops::Deref for DnsFirewallApiResponseSingle {
        type Target = DnsFirewallApiResponseCommon;
        fn deref(&self) -> &DnsFirewallApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallApiResponseSingle> for DnsFirewallApiResponseCommon {
        fn from(value: DnsFirewallApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsFirewallApiResponseCommon> for DnsFirewallApiResponseSingle {
        fn from(value: DnsFirewallApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///Attack mitigation settings
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Attack mitigation settings",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "When enabled, automatically mitigate random-prefix
    /// attacks to protect upstream DNS servers",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "only_when_upstream_unhealthy": {
    ///      "description": "Only mitigate attacks when upstream servers seem
    /// unhealthy",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallAttackMitigation(
        pub ::std::option::Option<DnsFirewallAttackMitigationInner>,
    );

    impl ::std::ops::Deref for DnsFirewallAttackMitigation {
        type Target = ::std::option::Option<DnsFirewallAttackMitigationInner>;
        fn deref(&self) -> &::std::option::Option<DnsFirewallAttackMitigationInner> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallAttackMitigation>
        for ::std::option::Option<DnsFirewallAttackMitigationInner>
    {
        fn from(value: DnsFirewallAttackMitigation) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<DnsFirewallAttackMitigationInner>>
        for DnsFirewallAttackMitigation
    {
        fn from(value: ::std::option::Option<DnsFirewallAttackMitigationInner>) -> Self {
            Self(value)
        }
    }

    ///Attack mitigation settings
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Attack mitigation settings",
    ///  "type": "object",
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "When enabled, automatically mitigate random-prefix
    /// attacks to protect upstream DNS servers",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "only_when_upstream_unhealthy": {
    ///      "description": "Only mitigate attacks when upstream servers seem
    /// unhealthy",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallAttackMitigationInner {
        ///When enabled, automatically mitigate random-prefix attacks to
        /// protect upstream DNS servers
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        ///Only mitigate attacks when upstream servers seem unhealthy
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub only_when_upstream_unhealthy: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for DnsFirewallAttackMitigationInner {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                only_when_upstream_unhealthy: Default::default(),
            }
        }
    }

    impl DnsFirewallAttackMitigationInner {
        pub fn builder() -> crate::dns::builder::DnsFirewallAttackMitigationInner {
            Default::default()
        }
    }

    ///Whether to refuse to answer queries for the ANY type
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to refuse to answer queries for the ANY type",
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
    pub struct DnsFirewallDeprecateAnyRequests(pub bool);

    impl ::std::ops::Deref for DnsFirewallDeprecateAnyRequests {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallDeprecateAnyRequests> for bool {
        fn from(value: DnsFirewallDeprecateAnyRequests) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnsFirewallDeprecateAnyRequests {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsFirewallDeprecateAnyRequests {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallDeprecateAnyRequests {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsFirewallDeprecateAnyRequests {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsFirewallDeprecateAnyRequests {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsFirewallDnsFirewallCluster`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "attack_mitigation": {
    ///      "$ref": "#/components/schemas/dns-firewall_attack_mitigation"
    ///    },
    ///    "deprecate_any_requests": {
    ///      "$ref": "#/components/schemas/dns-firewall_deprecate_any_requests"
    ///    },
    ///    "ecs_fallback": {
    ///      "$ref": "#/components/schemas/dns-firewall_ecs_fallback"
    ///    },
    ///    "maximum_cache_ttl": {
    ///      "$ref": "#/components/schemas/dns-firewall_maximum_cache_ttl"
    ///    },
    ///    "minimum_cache_ttl": {
    ///      "$ref": "#/components/schemas/dns-firewall_minimum_cache_ttl"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/dns-firewall_name"
    ///    },
    ///    "negative_cache_ttl": {
    ///      "$ref": "#/components/schemas/dns-firewall_negative_cache_ttl"
    ///    },
    ///    "ratelimit": {
    ///      "$ref": "#/components/schemas/dns-firewall_ratelimit"
    ///    },
    ///    "retries": {
    ///      "$ref": "#/components/schemas/dns-firewall_retries"
    ///    },
    ///    "upstream_ips": {
    ///      "$ref": "#/components/schemas/dns-firewall_upstream_ips"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallCluster {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attack_mitigation: ::std::option::Option<DnsFirewallAttackMitigation>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub deprecate_any_requests: ::std::option::Option<DnsFirewallDeprecateAnyRequests>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ecs_fallback: ::std::option::Option<DnsFirewallEcsFallback>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub maximum_cache_ttl: ::std::option::Option<DnsFirewallMaximumCacheTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub minimum_cache_ttl: ::std::option::Option<DnsFirewallMinimumCacheTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsFirewallName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub negative_cache_ttl: ::std::option::Option<DnsFirewallNegativeCacheTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ratelimit: ::std::option::Option<DnsFirewallRatelimit>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retries: ::std::option::Option<DnsFirewallRetries>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub upstream_ips: ::std::option::Option<DnsFirewallUpstreamIps>,
    }

    impl ::std::default::Default for DnsFirewallDnsFirewallCluster {
        fn default() -> Self {
            Self {
                attack_mitigation: Default::default(),
                deprecate_any_requests: Default::default(),
                ecs_fallback: Default::default(),
                maximum_cache_ttl: Default::default(),
                minimum_cache_ttl: Default::default(),
                name: Default::default(),
                negative_cache_ttl: Default::default(),
                ratelimit: Default::default(),
                retries: Default::default(),
                upstream_ips: Default::default(),
            }
        }
    }

    impl DnsFirewallDnsFirewallCluster {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallCluster {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallClusterPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_dns-firewall-cluster"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallDnsFirewallClusterPatch(pub DnsFirewallDnsFirewallCluster);

    impl ::std::ops::Deref for DnsFirewallDnsFirewallClusterPatch {
        type Target = DnsFirewallDnsFirewallCluster;
        fn deref(&self) -> &DnsFirewallDnsFirewallCluster {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallDnsFirewallClusterPatch> for DnsFirewallDnsFirewallCluster {
        fn from(value: DnsFirewallDnsFirewallClusterPatch) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsFirewallDnsFirewallCluster> for DnsFirewallDnsFirewallClusterPatch {
        fn from(value: DnsFirewallDnsFirewallCluster) -> Self {
            Self(value)
        }
    }

    ///`DnsFirewallDnsFirewallClusterResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_dns-firewall-cluster"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "dns_firewall_ips",
    ///        "id",
    ///        "modified_on"
    ///      ],
    ///      "properties": {
    ///        "dns_firewall_ips": {
    ///          "$ref": "#/components/schemas/dns-firewall_dns_firewall_ips"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-firewall_identifier"
    ///        },
    ///        "modified_on": {
    ///          "$ref": "#/components/schemas/dns-firewall_modified_on"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "deprecate_any_requests",
    ///    "ecs_fallback",
    ///    "maximum_cache_ttl",
    ///    "minimum_cache_ttl",
    ///    "name",
    ///    "negative_cache_ttl",
    ///    "ratelimit",
    ///    "retries",
    ///    "upstream_ips"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallClusterResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attack_mitigation: ::std::option::Option<DnsFirewallAttackMitigation>,
        pub deprecate_any_requests: DnsFirewallDeprecateAnyRequests,
        pub dns_firewall_ips: DnsFirewallDnsFirewallIps,
        pub ecs_fallback: DnsFirewallEcsFallback,
        pub id: DnsFirewallIdentifier,
        pub maximum_cache_ttl: DnsFirewallMaximumCacheTtl,
        pub minimum_cache_ttl: DnsFirewallMinimumCacheTtl,
        pub modified_on: DnsFirewallModifiedOn,
        pub name: DnsFirewallName,
        pub negative_cache_ttl: DnsFirewallNegativeCacheTtl,
        pub ratelimit: DnsFirewallRatelimit,
        pub retries: DnsFirewallRetries,
        pub upstream_ips: DnsFirewallUpstreamIps,
    }

    impl DnsFirewallDnsFirewallClusterResponse {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallClusterResponse {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallIps`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    [
    ///      "203.0.113.1",
    ///      "203.0.113.254",
    ///      "2001:DB8:AB::CF",
    ///      "2001:DB8:CD::CF"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string",
    ///    "anyOf": [
    ///      {
    ///        "description": "Cloudflare-assigned DNS IPv4 address",
    ///        "examples": [
    ///          "203.0.113.1"
    ///        ],
    ///        "type": "string",
    ///        "format": "ipv4",
    ///        "x-auditable": true
    ///      },
    ///      {
    ///        "description": "Cloudflare-assigned DNS IPv6 address",
    ///        "examples": [
    ///          "2001:DB8:ab::CF"
    ///        ],
    ///        "type": "string",
    ///        "format": "ipv6",
    ///        "x-auditable": true
    ///      }
    ///    ]
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallDnsFirewallIps(pub ::std::vec::Vec<DnsFirewallDnsFirewallIpsItem>);

    impl ::std::ops::Deref for DnsFirewallDnsFirewallIps {
        type Target = ::std::vec::Vec<DnsFirewallDnsFirewallIpsItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsFirewallDnsFirewallIpsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallDnsFirewallIps>
        for ::std::vec::Vec<DnsFirewallDnsFirewallIpsItem>
    {
        fn from(value: DnsFirewallDnsFirewallIps) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsFirewallDnsFirewallIpsItem>>
        for DnsFirewallDnsFirewallIps
    {
        fn from(value: ::std::vec::Vec<DnsFirewallDnsFirewallIpsItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsFirewallDnsFirewallIpsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "anyOf": [
    ///    {
    ///      "description": "Cloudflare-assigned DNS IPv4 address",
    ///      "examples": [
    ///        "203.0.113.1"
    ///      ],
    ///      "type": "string",
    ///      "format": "ipv4",
    ///      "x-auditable": true
    ///    },
    ///    {
    ///      "description": "Cloudflare-assigned DNS IPv6 address",
    ///      "examples": [
    ///        "2001:DB8:ab::CF"
    ///      ],
    ///      "type": "string",
    ///      "format": "ipv6",
    ///      "x-auditable": true
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallIpsItem {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<::std::net::Ipv4Addr>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<::std::net::Ipv6Addr>,
    }

    impl ::std::default::Default for DnsFirewallDnsFirewallIpsItem {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl DnsFirewallDnsFirewallIpsItem {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallIpsItem {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref":
    /// "#/components/schemas/dns-firewall_dns-firewall-cluster-response"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallResponseCollection {
        pub errors: DnsFirewallMessages,
        pub messages: DnsFirewallMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<DnsFirewallDnsFirewallClusterResponse>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsFirewallDnsFirewallResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsFirewallDnsFirewallResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallResponseCollection {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallResponseCollectionResultInfo`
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
    pub struct DnsFirewallDnsFirewallResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsFirewallDnsFirewallResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsFirewallDnsFirewallResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallReverseDns`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "ptr": {
    ///      "description": "Map of cluster IP addresses to PTR record
    /// contents",
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "description": "PTR record content",
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallReverseDns {
        ///Map of cluster IP addresses to PTR record contents
        #[serde(
            default,
            skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
        )]
        pub ptr: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    }

    impl ::std::default::Default for DnsFirewallDnsFirewallReverseDns {
        fn default() -> Self {
            Self {
                ptr: Default::default(),
            }
        }
    }

    impl DnsFirewallDnsFirewallReverseDns {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallReverseDns {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallReverseDnsPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-firewall_dns-firewall-reverse-dns"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallDnsFirewallReverseDnsPatch(pub DnsFirewallDnsFirewallReverseDns);

    impl ::std::ops::Deref for DnsFirewallDnsFirewallReverseDnsPatch {
        type Target = DnsFirewallDnsFirewallReverseDns;
        fn deref(&self) -> &DnsFirewallDnsFirewallReverseDns {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallDnsFirewallReverseDnsPatch>
        for DnsFirewallDnsFirewallReverseDns
    {
        fn from(value: DnsFirewallDnsFirewallReverseDnsPatch) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsFirewallDnsFirewallReverseDns>
        for DnsFirewallDnsFirewallReverseDnsPatch
    {
        fn from(value: DnsFirewallDnsFirewallReverseDns) -> Self {
            Self(value)
        }
    }

    ///`DnsFirewallDnsFirewallReverseDnsResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/
    /// dns-firewall_dns-firewall-reverse-dns-response_alt"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallReverseDnsResponse {
        pub errors: DnsFirewallMessages,
        pub messages: DnsFirewallMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsFirewallDnsFirewallReverseDnsResponseAlt>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsFirewallDnsFirewallReverseDnsResponse {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallReverseDnsResponse {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallReverseDnsResponseAlt`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/dns-firewall_dns-firewall-reverse-dns"
    ///    }
    ///  ],
    ///  "required": [
    ///    "ptr"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallReverseDnsResponseAlt {
        ///Map of cluster IP addresses to PTR record contents
        pub ptr: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    }

    impl DnsFirewallDnsFirewallReverseDnsResponseAlt {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallReverseDnsResponseAlt {
            Default::default()
        }
    }

    ///`DnsFirewallDnsFirewallSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/dns-firewall_dns-firewall-cluster-response"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallSingleResponse {
        pub errors: DnsFirewallMessages,
        pub messages: DnsFirewallMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsFirewallDnsFirewallClusterResponse>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsFirewallDnsFirewallSingleResponse {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallSingleResponse {
            Default::default()
        }
    }

    ///Whether to forward client IP (resolver) subnet if no EDNS Client Subnet
    /// is sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to forward client IP (resolver) subnet if no
    /// EDNS Client Subnet is sent",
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
    pub struct DnsFirewallEcsFallback(pub bool);

    impl ::std::ops::Deref for DnsFirewallEcsFallback {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallEcsFallback> for bool {
        fn from(value: DnsFirewallEcsFallback) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnsFirewallEcsFallback {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsFirewallEcsFallback {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallEcsFallback {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsFirewallEcsFallback {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsFirewallEcsFallback {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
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
    pub struct DnsFirewallIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsFirewallIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallIdentifier> for ::std::string::String {
        fn from(value: DnsFirewallIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsFirewallIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsFirewallIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsFirewallIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsFirewallIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DnsFirewallMaximumCacheTtl`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "By default, Cloudflare attempts to cache responses for
    /// as long as\nindicated by the TTL received from upstream nameservers.
    /// This setting\nsets an upper bound on this duration. For caching
    /// purposes, higher TTLs\nwill be decreased to the maximum value defined by
    /// this setting.\n\nThis setting does not affect the TTL value in the DNS
    /// response\nCloudflare returns to clients. Cloudflare will always forward
    /// the TTL\nvalue received from upstream nameservers.\n",
    ///  "examples": [
    ///    900
    ///  ],
    ///  "type": "number",
    ///  "maximum": 36000.0,
    ///  "minimum": 30.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallMaximumCacheTtl(pub f64);

    impl ::std::ops::Deref for DnsFirewallMaximumCacheTtl {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallMaximumCacheTtl> for f64 {
        fn from(value: DnsFirewallMaximumCacheTtl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsFirewallMaximumCacheTtl {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsFirewallMaximumCacheTtl {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallMaximumCacheTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsFirewallMaximumCacheTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsFirewallMaximumCacheTtl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsFirewallMessages`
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
    pub struct DnsFirewallMessages(pub ::std::vec::Vec<DnsFirewallMessagesItem>);

    impl ::std::ops::Deref for DnsFirewallMessages {
        type Target = ::std::vec::Vec<DnsFirewallMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsFirewallMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallMessages> for ::std::vec::Vec<DnsFirewallMessagesItem> {
        fn from(value: DnsFirewallMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsFirewallMessagesItem>> for DnsFirewallMessages {
        fn from(value: ::std::vec::Vec<DnsFirewallMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsFirewallMessagesItem`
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
    pub struct DnsFirewallMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsFirewallMessagesItemSource>,
    }

    impl DnsFirewallMessagesItem {
        pub fn builder() -> crate::dns::builder::DnsFirewallMessagesItem {
            Default::default()
        }
    }

    ///`DnsFirewallMessagesItemSource`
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
    pub struct DnsFirewallMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsFirewallMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsFirewallMessagesItemSource {
        pub fn builder() -> crate::dns::builder::DnsFirewallMessagesItemSource {
            Default::default()
        }
    }

    ///`DnsFirewallMinimumCacheTtl`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "By default, Cloudflare attempts to cache responses for
    /// as long as\nindicated by the TTL received from upstream nameservers.
    /// This setting\nsets a lower bound on this duration. For caching purposes,
    /// lower TTLs\nwill be increased to the minimum value defined by this
    /// setting.\n\nThis setting does not affect the TTL value in the DNS
    /// response\nCloudflare returns to clients. Cloudflare will always forward
    /// the TTL\nvalue received from upstream nameservers.\n\nNote that, even
    /// with this setting, there is no guarantee that a\nresponse will be cached
    /// for at least the specified duration. Cached\nresponses may be removed
    /// earlier for capacity or other operational\nreasons.\n",
    ///  "examples": [
    ///    60
    ///  ],
    ///  "type": "number",
    ///  "maximum": 36000.0,
    ///  "minimum": 30.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallMinimumCacheTtl(pub f64);

    impl ::std::ops::Deref for DnsFirewallMinimumCacheTtl {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallMinimumCacheTtl> for f64 {
        fn from(value: DnsFirewallMinimumCacheTtl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsFirewallMinimumCacheTtl {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsFirewallMinimumCacheTtl {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallMinimumCacheTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsFirewallMinimumCacheTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsFirewallMinimumCacheTtl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Last modification of DNS Firewall cluster
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Last modification of DNS Firewall cluster",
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
    pub struct DnsFirewallModifiedOn(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for DnsFirewallModifiedOn {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallModifiedOn> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: DnsFirewallModifiedOn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for DnsFirewallModifiedOn {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsFirewallModifiedOn {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallModifiedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsFirewallModifiedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsFirewallModifiedOn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///DNS Firewall cluster name
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "DNS Firewall cluster name",
    ///  "examples": [
    ///    "My Awesome DNS Firewall cluster"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 160,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct DnsFirewallName(::std::string::String);

    impl ::std::ops::Deref for DnsFirewallName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallName> for ::std::string::String {
        fn from(value: DnsFirewallName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsFirewallName {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 160usize {
                return Err("longer than 160 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsFirewallName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsFirewallName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsFirewallName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///This setting controls how long DNS Firewall should cache negative
    ///responses (e.g., NXDOMAIN) from the upstream servers.
    ///
    ///This setting does not affect the TTL value in the DNS response
    ///Cloudflare returns to clients. Cloudflare will always forward the TTL
    ///value received from upstream nameservers.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "This setting controls how long DNS Firewall should
    /// cache negative\nresponses (e.g., NXDOMAIN) from the upstream
    /// servers.\n\nThis setting does not affect the TTL value in the DNS
    /// response\nCloudflare returns to clients. Cloudflare will always forward
    /// the TTL\nvalue received from upstream nameservers.\n",
    ///  "examples": [
    ///    900
    ///  ],
    ///  "type": [
    ///    "number",
    ///    "null"
    ///  ],
    ///  "maximum": 36000.0,
    ///  "minimum": 30.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallNegativeCacheTtl(pub ::std::option::Option<f64>);

    impl ::std::ops::Deref for DnsFirewallNegativeCacheTtl {
        type Target = ::std::option::Option<f64>;
        fn deref(&self) -> &::std::option::Option<f64> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallNegativeCacheTtl> for ::std::option::Option<f64> {
        fn from(value: DnsFirewallNegativeCacheTtl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<f64>> for DnsFirewallNegativeCacheTtl {
        fn from(value: ::std::option::Option<f64>) -> Self {
            Self(value)
        }
    }

    ///Ratelimit in queries per second per datacenter (applies to DNS queries
    /// sent to the upstream nameservers configured on the cluster)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Ratelimit in queries per second per datacenter (applies
    /// to DNS queries sent to the upstream nameservers configured on the
    /// cluster)",
    ///  "examples": [
    ///    600
    ///  ],
    ///  "type": [
    ///    "number",
    ///    "null"
    ///  ],
    ///  "maximum": 1000000000.0,
    ///  "minimum": 100.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallRatelimit(pub ::std::option::Option<f64>);

    impl ::std::ops::Deref for DnsFirewallRatelimit {
        type Target = ::std::option::Option<f64>;
        fn deref(&self) -> &::std::option::Option<f64> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallRatelimit> for ::std::option::Option<f64> {
        fn from(value: DnsFirewallRatelimit) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<f64>> for DnsFirewallRatelimit {
        fn from(value: ::std::option::Option<f64>) -> Self {
            Self(value)
        }
    }

    ///`DnsFirewallRetries`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Number of retries for fetching DNS responses from
    /// upstream nameservers (not counting the initial attempt)",
    ///  "examples": [
    ///    2
    ///  ],
    ///  "type": "number",
    ///  "maximum": 2.0,
    ///  "minimum": 0.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallRetries(pub f64);

    impl ::std::ops::Deref for DnsFirewallRetries {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallRetries> for f64 {
        fn from(value: DnsFirewallRetries) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsFirewallRetries {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsFirewallRetries {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallRetries {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsFirewallRetries {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsFirewallRetries {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsFirewallUpstreamIps`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    [
    ///      "192.0.2.1",
    ///      "198.51.100.1",
    ///      "2001:DB8:100::CF"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "minLength": 1,
    ///  "items": {
    ///    "type": "string",
    ///    "anyOf": [
    ///      {
    ///        "description": "Upstream DNS Server IPv4 address",
    ///        "examples": [
    ///          "192.0.2.1"
    ///        ],
    ///        "type": "string",
    ///        "format": "ipv4",
    ///        "x-auditable": true
    ///      },
    ///      {
    ///        "description": "Upstream DNS Server IPv6 address",
    ///        "examples": [
    ///          "2001:DB8:100::CF"
    ///        ],
    ///        "type": "string",
    ///        "format": "ipv6",
    ///        "x-auditable": true
    ///      }
    ///    ]
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsFirewallUpstreamIps(pub ::std::vec::Vec<DnsFirewallUpstreamIpsItem>);

    impl ::std::ops::Deref for DnsFirewallUpstreamIps {
        type Target = ::std::vec::Vec<DnsFirewallUpstreamIpsItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsFirewallUpstreamIpsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallUpstreamIps> for ::std::vec::Vec<DnsFirewallUpstreamIpsItem> {
        fn from(value: DnsFirewallUpstreamIps) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsFirewallUpstreamIpsItem>> for DnsFirewallUpstreamIps {
        fn from(value: ::std::vec::Vec<DnsFirewallUpstreamIpsItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsFirewallUpstreamIpsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "anyOf": [
    ///    {
    ///      "description": "Upstream DNS Server IPv4 address",
    ///      "examples": [
    ///        "192.0.2.1"
    ///      ],
    ///      "type": "string",
    ///      "format": "ipv4",
    ///      "x-auditable": true
    ///    },
    ///    {
    ///      "description": "Upstream DNS Server IPv6 address",
    ///      "examples": [
    ///        "2001:DB8:100::CF"
    ///      ],
    ///      "type": "string",
    ///      "format": "ipv6",
    ///      "x-auditable": true
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallUpstreamIpsItem {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<::std::net::Ipv4Addr>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<::std::net::Ipv6Addr>,
    }

    impl ::std::default::Default for DnsFirewallUpstreamIpsItem {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl DnsFirewallUpstreamIpsItem {
        pub fn builder() -> crate::dns::builder::DnsFirewallUpstreamIpsItem {
            Default::default()
        }
    }

    ///`DnsRecordsARecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "A Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "A valid IPv4 address."
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "A"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "A"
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
    pub struct DnsRecordsARecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///A valid IPv4 address.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsARecordType>,
    }

    impl ::std::default::Default for DnsRecordsARecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsARecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsARecord {
            Default::default()
        }
    }

    ///`DnsRecordsAaaaRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "AAAA Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "A valid IPv6 address."
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "AAAA"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "AAAA"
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
    pub struct DnsRecordsAaaaRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///A valid IPv6 address.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsAaaaRecordType>,
    }

    impl ::std::default::Default for DnsRecordsAaaaRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsAaaaRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsAaaaRecord {
            Default::default()
        }
    }

    ///`DnsRecordsApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-common"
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
    pub struct DnsRecordsApiResponseCollection {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsRecordsApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsApiResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsRecordsApiResponseCollection {
            Default::default()
        }
    }

    ///`DnsRecordsApiResponseCollectionResultInfo`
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
    pub struct DnsRecordsApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsRecordsApiResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsRecordsApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsRecordsApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/dns-records_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dns-records_messages"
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
    pub struct DnsRecordsApiResponseCommon {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsApiResponseCommon {
        pub fn builder() -> crate::dns::builder::DnsRecordsApiResponseCommon {
            Default::default()
        }
    }

    ///`DnsRecordsApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/dns-records_messages"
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
    ///          "$ref": "#/components/schemas/dns-records_messages"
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
    pub struct DnsRecordsApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DnsRecordsApiResponseCommonFailureErrorsItem>,
        pub messages: DnsRecordsMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsApiResponseCommonFailure {
        pub fn builder() -> crate::dns::builder::DnsRecordsApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DnsRecordsApiResponseCommonFailureErrorsItem`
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
    pub struct DnsRecordsApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsRecordsApiResponseCommonFailureErrorsItemSource>,
    }

    impl DnsRecordsApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dns::builder::DnsRecordsApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DnsRecordsApiResponseCommonFailureErrorsItemSource`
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
    pub struct DnsRecordsApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsRecordsApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dns::builder::DnsRecordsApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DnsRecordsApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsApiResponseSingle(pub DnsRecordsApiResponseCommon);

    impl ::std::ops::Deref for DnsRecordsApiResponseSingle {
        type Target = DnsRecordsApiResponseCommon;
        fn deref(&self) -> &DnsRecordsApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsApiResponseSingle> for DnsRecordsApiResponseCommon {
        fn from(value: DnsRecordsApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsRecordsApiResponseCommon> for DnsRecordsApiResponseSingle {
        fn from(value: DnsRecordsApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`DnsRecordsCaaRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "CAA Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted CAA content. See 'data' to set CAA
    /// properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a CAA record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "flags": {
    ///              "description": "Flags for the CAA record.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "tag": {
    ///              "description": "Name of the property controlled by this
    /// record (e.g.: issue, issuewild, iodef).",
    ///              "examples": [
    ///                "issue"
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "value": {
    ///              "description": "Value of the record. This field's semantics
    /// depend on the chosen tag.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "CAA"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "CAA"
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
    pub struct DnsRecordsCaaRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted CAA content. See 'data' to set CAA properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsCaaRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsCaaRecordType>,
    }

    impl ::std::default::Default for DnsRecordsCaaRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsCaaRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsCaaRecord {
            Default::default()
        }
    }

    ///Components of a CAA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CAA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "flags": {
    ///      "description": "Flags for the CAA record.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "tag": {
    ///      "description": "Name of the property controlled by this record
    /// (e.g.: issue, issuewild, iodef).",
    ///      "examples": [
    ///        "issue"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "description": "Value of the record. This field's semantics depend
    /// on the chosen tag.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsCaaRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        ///Name of the property controlled by this record (e.g.: issue,
        /// issuewild, iodef).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<::std::string::String>,
        ///Value of the record. This field's semantics depend on the chosen
        /// tag.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsCaaRecordData {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                tag: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsCaaRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsCaaRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsCertRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "CERT Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted CERT content. See 'data' to set CERT
    /// properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a CERT record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "algorithm": {
    ///              "description": "Algorithm.",
    ///              "examples": [
    ///                8
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "certificate": {
    ///              "description": "Certificate.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "key_tag": {
    ///              "description": "Key Tag.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "type": {
    ///              "description": "Type.",
    ///              "examples": [
    ///                9
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "CERT"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "CERT"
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
    pub struct DnsRecordsCertRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted CERT content. See 'data' to set CERT properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsCertRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsCertRecordType>,
    }

    impl ::std::default::Default for DnsRecordsCertRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsCertRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsCertRecord {
            Default::default()
        }
    }

    ///Components of a CERT record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CERT record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        8
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        9
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsCertRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsCertRecordData {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                certificate: Default::default(),
                key_tag: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsCertRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsCertRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsCnameRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "CNAME Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "A valid hostname. Must not match the record's
    /// name."
    ///        },
    ///        "settings": {
    ///          "type": "object",
    ///          "properties": {
    ///            "flatten_cname": {
    ///              "description": "If enabled, causes the CNAME record to be
    /// resolved externally and the resulting address records (e.g., A and AAAA)
    /// to be returned instead of the CNAME record itself. This setting is
    /// unavailable for proxied records, since they are always flattened.",
    ///              "examples": [
    ///                true
    ///              ],
    ///              "type": "boolean",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "CNAME"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "CNAME"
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
    pub struct DnsRecordsCnameRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///A valid hostname. Must not match the record's name.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsCnameRecordSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsCnameRecordType>,
    }

    impl ::std::default::Default for DnsRecordsCnameRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsCnameRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsCnameRecord {
            Default::default()
        }
    }

    ///`DnsRecordsCnameRecordSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "flatten_cname": {
    ///      "description": "If enabled, causes the CNAME record to be resolved
    /// externally and the resulting address records (e.g., A and AAAA) to be
    /// returned instead of the CNAME record itself. This setting is unavailable
    /// for proxied records, since they are always flattened.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ipv4_only": {
    ///      "description": "When enabled, only A records will be generated, and
    /// AAAA records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ipv6_only": {
    ///      "description": "When enabled, only AAAA records will be generated,
    /// and A records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsCnameRecordSettings {
        ///If enabled, causes the CNAME record to be resolved externally and
        /// the resulting address records (e.g., A and AAAA) to be returned
        /// instead of the CNAME record itself. This setting is unavailable for
        /// proxied records, since they are always flattened.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flatten_cname: ::std::option::Option<bool>,
        ///When enabled, only A records will be generated, and AAAA records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv4_only: ::std::option::Option<bool>,
        ///When enabled, only AAAA records will be generated, and A records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv6_only: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for DnsRecordsCnameRecordSettings {
        fn default() -> Self {
            Self {
                flatten_cname: Default::default(),
                ipv4_only: Default::default(),
                ipv6_only: Default::default(),
            }
        }
    }

    impl DnsRecordsCnameRecordSettings {
        pub fn builder() -> crate::dns::builder::DnsRecordsCnameRecordSettings {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordBatchDelete`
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
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "id"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchDelete {
        pub id: DnsRecordsIdentifier,
    }

    impl DnsRecordsDnsRecordBatchDelete {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchDelete {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordBatchPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-patch"
    ///    }
    ///  ],
    ///  "required": [
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/dns-records_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordBatchPatch {
        Variant0(DnsRecordsDnsRecordBatchPatchVariant0),
        Variant1(DnsRecordsDnsRecordBatchPatchVariant1),
    }

    impl ::std::convert::From<DnsRecordsDnsRecordBatchPatchVariant0> for DnsRecordsDnsRecordBatchPatch {
        fn from(value: DnsRecordsDnsRecordBatchPatchVariant0) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordBatchPatchVariant1> for DnsRecordsDnsRecordBatchPatch {
        fn from(value: DnsRecordsDnsRecordBatchPatchVariant1) -> Self {
            Self::Variant1(value)
        }
    }

    ///`DnsRecordsDnsRecordBatchPatchVariant0`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-without-data"
    ///    },
    ///    {
    ///      "not": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordBatchPatchVariant0 {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid IPv4 address.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant0Type>,
        },
        Variant1 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid IPv6 address.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant1Type>,
        },
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid hostname. Must not match the record's name.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant2Settings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant2Type>,
        },
        Variant3 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid mail server hostname.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            priority: ::std::option::Option<DnsRecordsPriority>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant3Type>,
        },
        Variant4 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid name server host name.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant4Type>,
        },
        Variant5 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A single Base64-encoded OpenPGP Transferable Public Key (RFC
            /// 4880 Section 11.1)
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant5Type>,
        },
        Variant6 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Domain name pointing to the address.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant6Type>,
        },
        Variant7 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Text content for the record. The content must consist of quoted
            /// "character strings" (RFC 1035), each with a length of up to 255
            /// bytes. Strings exceeding this allowed maximum length are
            /// automatically split.
            ///
            ///Learn more at <https://www.cloudflare.com/learning/dns/dns-records/dns-txt-record/>.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant0Variant7Type>,
        },
    }

    ///`DnsRecordsDnsRecordBatchPatchVariant0Variant2Settings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "flatten_cname": {
    ///      "description": "If enabled, causes the CNAME record to be resolved
    /// externally and the resulting address records (e.g., A and AAAA) to be
    /// returned instead of the CNAME record itself. This setting is unavailable
    /// for proxied records, since they are always flattened.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ipv4_only": {
    ///      "description": "When enabled, only A records will be generated, and
    /// AAAA records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ipv6_only": {
    ///      "description": "When enabled, only AAAA records will be generated,
    /// and A records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant0Variant2Settings {
        ///If enabled, causes the CNAME record to be resolved externally and
        /// the resulting address records (e.g., A and AAAA) to be returned
        /// instead of the CNAME record itself. This setting is unavailable for
        /// proxied records, since they are always flattened.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flatten_cname: ::std::option::Option<bool>,
        ///When enabled, only A records will be generated, and AAAA records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv4_only: ::std::option::Option<bool>,
        ///When enabled, only AAAA records will be generated, and A records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv6_only: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant0Variant2Settings {
        fn default() -> Self {
            Self {
                flatten_cname: Default::default(),
                ipv4_only: Default::default(),
                ipv6_only: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant0Variant2Settings {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant0Variant2Settings {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordBatchPatchVariant1`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///    },
    ///    {
    ///      "not": {
    ///        "$ref":
    /// "#/components/schemas/dns-records_dns-record-without-data"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordBatchPatchVariant1 {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted CAA content. See 'data' to set CAA properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant0Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant0Type>,
        },
        Variant1 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted CERT content. See 'data' to set CERT properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant1Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant1Type>,
        },
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted DNSKEY content. See 'data' to set DNSKEY properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant2Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant2Type>,
        },
        Variant3 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted DS content. See 'data' to set DS properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant3Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant3Type>,
        },
        Variant4 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted HTTPS content. See 'data' to set HTTPS properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant4Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant4Type>,
        },
        Variant5 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted LOC content. See 'data' to set LOC properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant5Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant5Type>,
        },
        Variant6 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted NAPTR content. See 'data' to set NAPTR properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant6Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant6Type>,
        },
        Variant7 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted SMIMEA content. See 'data' to set SMIMEA properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant7Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant7Type>,
        },
        Variant8 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Priority, weight, port, and SRV target. See 'data' for setting
            /// the individual component values.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant8Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant8Type>,
        },
        Variant9 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted SSHFP content. See 'data' to set SSHFP properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant9Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant9Type>,
        },
        Variant10 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted SVCB content. See 'data' to set SVCB properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant10Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant10Type>,
        },
        Variant11 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted TLSA content. See 'data' to set TLSA properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant11Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant11Type>,
        },
        Variant12 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted URI content. See 'data' to set URI properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant12Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            priority: ::std::option::Option<DnsRecordsPriority>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant12Type>,
        },
    }

    ///Components of a CAA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CAA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags for the CAA record.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": {
    ///      "description": "Name of the property controlled by this record
    /// (e.g.: issue, issuewild, iodef).",
    ///      "examples": [
    ///        "issue"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value of the record. This field's semantics depend
    /// on the chosen tag.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant0Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        ///Name of the property controlled by this record (e.g.: issue,
        /// issuewild, iodef).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<::std::string::String>,
        ///Value of the record. This field's semantics depend on the chosen
        /// tag.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant0Data {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                tag: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant0Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant0Data {
            Default::default()
        }
    }

    ///Components of a SVCB record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SVCB record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant10Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant10Data {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant10Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant10Data {
            Default::default()
        }
    }

    ///Components of a TLSA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a TLSA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant11Data {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant11Data {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant11Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant11Data {
            Default::default()
        }
    }

    ///Components of a URI record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a URI record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "The record content.",
    ///      "examples": [
    ///        "http://example.com/example.html"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant12Data {
        ///The record content.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant12Data {
        fn default() -> Self {
            Self {
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant12Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant12Data {
            Default::default()
        }
    }

    ///Components of a CERT record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CERT record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        8
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        9
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant1Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant1Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                certificate: Default::default(),
                key_tag: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant1Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant1Data {
            Default::default()
        }
    }

    ///Components of a DNSKEY record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DNSKEY record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": {
    ///      "description": "Protocol.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "public_key": {
    ///      "description": "Public Key.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant2Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub protocol: ::std::option::Option<f64>,
        ///Public Key.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant2Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                flags: Default::default(),
                protocol: Default::default(),
                public_key: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant2Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant2Data {
            Default::default()
        }
    }

    ///Components of a DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": {
    ///      "description": "Digest.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest_type": {
    ///      "description": "Digest Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant3Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Digest.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant3Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                digest: Default::default(),
                digest_type: Default::default(),
                key_tag: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant3Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant3Data {
            Default::default()
        }
    }

    ///Components of a HTTPS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a HTTPS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant4Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant4Data {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant4Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant4Data {
            Default::default()
        }
    }

    ///Components of a LOC record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a LOC record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": {
    ///      "description": "Altitude of location in meters.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 42849672.95,
    ///      "minimum": -100000.0,
    ///      "x-auditable": true
    ///    },
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": {
    ///      "description": "Degrees of latitude.",
    ///      "examples": [
    ///        37
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_direction": {
    ///      "description": "Latitude direction.",
    ///      "examples": [
    ///        "N"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "N",
    ///        "S"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "lat_minutes": {
    ///      "description": "Minutes of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_seconds": {
    ///      "description": "Seconds of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_degrees": {
    ///      "description": "Degrees of longitude.",
    ///      "examples": [
    ///        122
    ///      ],
    ///      "type": "number",
    ///      "maximum": 180.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_direction": {
    ///      "description": "Longitude direction.",
    ///      "examples": [
    ///        "W"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "E",
    ///        "W"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "long_minutes": {
    ///      "description": "Minutes of longitude.",
    ///      "examples": [
    ///        23
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_seconds": {
    ///      "description": "Seconds of longitude.",
    ///      "examples": [
    ///        35
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": {
    ///      "description": "Horizontal precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_vert": {
    ///      "description": "Vertical precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": {
    ///      "description": "Size of location in meters.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant5Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub altitude: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_degrees: ::std::option::Option<f64>,
        ///Latitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_direction:
            ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant5DataLatDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_degrees: ::std::option::Option<f64>,
        ///Longitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_direction:
            ::std::option::Option<DnsRecordsDnsRecordBatchPatchVariant1Variant5DataLongDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_horz: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_vert: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub size: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant5Data {
        fn default() -> Self {
            Self {
                altitude: Default::default(),
                lat_degrees: Default::default(),
                lat_direction: Default::default(),
                lat_minutes: Default::default(),
                lat_seconds: Default::default(),
                long_degrees: Default::default(),
                long_direction: Default::default(),
                long_minutes: Default::default(),
                long_seconds: Default::default(),
                precision_horz: Default::default(),
                precision_vert: Default::default(),
                size: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant5Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant5Data {
            Default::default()
        }
    }

    ///Components of a NAPTR record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a NAPTR record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": {
    ///      "description": "Order.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": {
    ///      "description": "Preference.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": {
    ///      "description": "Regex.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "replacement": {
    ///      "description": "Replacement.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "selector": false,
    ///    "service": {
    ///      "description": "Service.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant6Data {
        ///Flags.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub order: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preference: ::std::option::Option<f64>,
        ///Regex.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub regex: ::std::option::Option<::std::string::String>,
        ///Replacement.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub replacement: ::std::option::Option<::std::string::String>,
        ///Service.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub service: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant6Data {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                order: Default::default(),
                preference: Default::default(),
                regex: Default::default(),
                replacement: Default::default(),
                service: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant6Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant6Data {
            Default::default()
        }
    }

    ///Components of a SMIMEA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SMIMEA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant7Data {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant7Data {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant7Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant7Data {
            Default::default()
        }
    }

    ///Components of a SRV record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SRV record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": {
    ///      "description": "The port of the service.",
    ///      "examples": [
    ///        8806
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "$ref": "#/components/schemas/dns-records_priority"
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "A valid hostname.",
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string",
    ///      "format": "hostname",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant8Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<DnsRecordsPriority>,
        ///A valid hostname.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant8Data {
        fn default() -> Self {
            Self {
                port: Default::default(),
                priority: Default::default(),
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant8Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant8Data {
            Default::default()
        }
    }

    ///Components of a SSHFP record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SSHFP record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        2
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": {
    ///      "description": "Fingerprint.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPatchVariant1Variant9Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Fingerprint.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fingerprint: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPatchVariant1Variant9Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                fingerprint: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPatchVariant1Variant9Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPatchVariant1Variant9Data {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordBatchPost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-post"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsDnsRecordBatchPost(pub DnsRecordsDnsRecordPost);

    impl ::std::ops::Deref for DnsRecordsDnsRecordBatchPost {
        type Target = DnsRecordsDnsRecordPost;
        fn deref(&self) -> &DnsRecordsDnsRecordPost {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordBatchPost> for DnsRecordsDnsRecordPost {
        fn from(value: DnsRecordsDnsRecordBatchPost) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordPost> for DnsRecordsDnsRecordBatchPost {
        fn from(value: DnsRecordsDnsRecordPost) -> Self {
            Self(value)
        }
    }

    ///`DnsRecordsDnsRecordBatchPut`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-post"
    ///    }
    ///  ],
    ///  "required": [
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/dns-records_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordBatchPut {
        Variant0(DnsRecordsDnsRecordBatchPutVariant0),
        Variant1(DnsRecordsDnsRecordBatchPutVariant1),
    }

    impl ::std::convert::From<DnsRecordsDnsRecordBatchPutVariant0> for DnsRecordsDnsRecordBatchPut {
        fn from(value: DnsRecordsDnsRecordBatchPutVariant0) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordBatchPutVariant1> for DnsRecordsDnsRecordBatchPut {
        fn from(value: DnsRecordsDnsRecordBatchPutVariant1) -> Self {
            Self::Variant1(value)
        }
    }

    ///`DnsRecordsDnsRecordBatchPutVariant0`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-without-data"
    ///    },
    ///    {
    ///      "not": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordBatchPutVariant0 {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid IPv4 address.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant0Type>,
        },
        Variant1 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid IPv6 address.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant1Type>,
        },
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid hostname. Must not match the record's name.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant2Settings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant2Type>,
        },
        Variant3 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid mail server hostname.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            priority: ::std::option::Option<DnsRecordsPriority>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant3Type>,
        },
        Variant4 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A valid name server host name.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant4Type>,
        },
        Variant5 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///A single Base64-encoded OpenPGP Transferable Public Key (RFC
            /// 4880 Section 11.1)
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant5Type>,
        },
        Variant6 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Domain name pointing to the address.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant6Type>,
        },
        Variant7 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Text content for the record. The content must consist of quoted
            /// "character strings" (RFC 1035), each with a length of up to 255
            /// bytes. Strings exceeding this allowed maximum length are
            /// automatically split.
            ///
            ///Learn more at <https://www.cloudflare.com/learning/dns/dns-records/dns-txt-record/>.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant0Variant7Type>,
        },
    }

    ///`DnsRecordsDnsRecordBatchPutVariant0Variant2Settings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "flatten_cname": {
    ///      "description": "If enabled, causes the CNAME record to be resolved
    /// externally and the resulting address records (e.g., A and AAAA) to be
    /// returned instead of the CNAME record itself. This setting is unavailable
    /// for proxied records, since they are always flattened.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ipv4_only": {
    ///      "description": "When enabled, only A records will be generated, and
    /// AAAA records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ipv6_only": {
    ///      "description": "When enabled, only AAAA records will be generated,
    /// and A records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant0Variant2Settings {
        ///If enabled, causes the CNAME record to be resolved externally and
        /// the resulting address records (e.g., A and AAAA) to be returned
        /// instead of the CNAME record itself. This setting is unavailable for
        /// proxied records, since they are always flattened.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flatten_cname: ::std::option::Option<bool>,
        ///When enabled, only A records will be generated, and AAAA records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv4_only: ::std::option::Option<bool>,
        ///When enabled, only AAAA records will be generated, and A records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv6_only: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant0Variant2Settings {
        fn default() -> Self {
            Self {
                flatten_cname: Default::default(),
                ipv4_only: Default::default(),
                ipv6_only: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant0Variant2Settings {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant0Variant2Settings {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordBatchPutVariant1`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///    },
    ///    {
    ///      "not": {
    ///        "$ref":
    /// "#/components/schemas/dns-records_dns-record-without-data"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordBatchPutVariant1 {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted CAA content. See 'data' to set CAA properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant0Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant0Type>,
        },
        Variant1 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted CERT content. See 'data' to set CERT properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant1Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant1Type>,
        },
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted DNSKEY content. See 'data' to set DNSKEY properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant2Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant2Type>,
        },
        Variant3 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted DS content. See 'data' to set DS properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant3Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant3Type>,
        },
        Variant4 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted HTTPS content. See 'data' to set HTTPS properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant4Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant4Type>,
        },
        Variant5 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted LOC content. See 'data' to set LOC properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant5Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant5Type>,
        },
        Variant6 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted NAPTR content. See 'data' to set NAPTR properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant6Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant6Type>,
        },
        Variant7 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted SMIMEA content. See 'data' to set SMIMEA properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant7Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant7Type>,
        },
        Variant8 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Priority, weight, port, and SRV target. See 'data' for setting
            /// the individual component values.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant8Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant8Type>,
        },
        Variant9 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted SSHFP content. See 'data' to set SSHFP properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant9Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant9Type>,
        },
        Variant10 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted SVCB content. See 'data' to set SVCB properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant10Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant10Type>,
        },
        Variant11 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted TLSA content. See 'data' to set TLSA properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant11Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant11Type>,
        },
        Variant12 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<DnsRecordsComment>,
            ///Formatted URI content. See 'data' to set URI properties.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            content: ::std::option::Option<::serde_json::Value>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            data: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant12Data>,
            id: DnsRecordsIdentifier,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<DnsRecordsName>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            priority: ::std::option::Option<DnsRecordsPriority>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            proxied: ::std::option::Option<DnsRecordsProxied>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            settings: ::std::option::Option<DnsRecordsSettings>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags: ::std::option::Option<DnsRecordsTags>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ttl: ::std::option::Option<DnsRecordsTtl>,
            ///Record type.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant12Type>,
        },
    }

    ///Components of a CAA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CAA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags for the CAA record.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": {
    ///      "description": "Name of the property controlled by this record
    /// (e.g.: issue, issuewild, iodef).",
    ///      "examples": [
    ///        "issue"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value of the record. This field's semantics depend
    /// on the chosen tag.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant0Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        ///Name of the property controlled by this record (e.g.: issue,
        /// issuewild, iodef).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<::std::string::String>,
        ///Value of the record. This field's semantics depend on the chosen
        /// tag.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant0Data {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                tag: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant0Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant0Data {
            Default::default()
        }
    }

    ///Components of a SVCB record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SVCB record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant10Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant10Data {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant10Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant10Data {
            Default::default()
        }
    }

    ///Components of a TLSA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a TLSA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant11Data {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant11Data {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant11Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant11Data {
            Default::default()
        }
    }

    ///Components of a URI record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a URI record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "The record content.",
    ///      "examples": [
    ///        "http://example.com/example.html"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant12Data {
        ///The record content.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant12Data {
        fn default() -> Self {
            Self {
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant12Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant12Data {
            Default::default()
        }
    }

    ///Components of a CERT record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CERT record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        8
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        9
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant1Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant1Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                certificate: Default::default(),
                key_tag: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant1Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant1Data {
            Default::default()
        }
    }

    ///Components of a DNSKEY record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DNSKEY record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": {
    ///      "description": "Protocol.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "public_key": {
    ///      "description": "Public Key.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant2Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub protocol: ::std::option::Option<f64>,
        ///Public Key.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant2Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                flags: Default::default(),
                protocol: Default::default(),
                public_key: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant2Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant2Data {
            Default::default()
        }
    }

    ///Components of a DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": {
    ///      "description": "Digest.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest_type": {
    ///      "description": "Digest Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant3Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Digest.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant3Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                digest: Default::default(),
                digest_type: Default::default(),
                key_tag: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant3Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant3Data {
            Default::default()
        }
    }

    ///Components of a HTTPS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a HTTPS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant4Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant4Data {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant4Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant4Data {
            Default::default()
        }
    }

    ///Components of a LOC record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a LOC record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": {
    ///      "description": "Altitude of location in meters.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 42849672.95,
    ///      "minimum": -100000.0,
    ///      "x-auditable": true
    ///    },
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": {
    ///      "description": "Degrees of latitude.",
    ///      "examples": [
    ///        37
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_direction": {
    ///      "description": "Latitude direction.",
    ///      "examples": [
    ///        "N"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "N",
    ///        "S"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "lat_minutes": {
    ///      "description": "Minutes of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_seconds": {
    ///      "description": "Seconds of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_degrees": {
    ///      "description": "Degrees of longitude.",
    ///      "examples": [
    ///        122
    ///      ],
    ///      "type": "number",
    ///      "maximum": 180.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_direction": {
    ///      "description": "Longitude direction.",
    ///      "examples": [
    ///        "W"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "E",
    ///        "W"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "long_minutes": {
    ///      "description": "Minutes of longitude.",
    ///      "examples": [
    ///        23
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_seconds": {
    ///      "description": "Seconds of longitude.",
    ///      "examples": [
    ///        35
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": {
    ///      "description": "Horizontal precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_vert": {
    ///      "description": "Vertical precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": {
    ///      "description": "Size of location in meters.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant5Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub altitude: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_degrees: ::std::option::Option<f64>,
        ///Latitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_direction:
            ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant5DataLatDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_degrees: ::std::option::Option<f64>,
        ///Longitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_direction:
            ::std::option::Option<DnsRecordsDnsRecordBatchPutVariant1Variant5DataLongDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_horz: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_vert: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub size: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant5Data {
        fn default() -> Self {
            Self {
                altitude: Default::default(),
                lat_degrees: Default::default(),
                lat_direction: Default::default(),
                lat_minutes: Default::default(),
                lat_seconds: Default::default(),
                long_degrees: Default::default(),
                long_direction: Default::default(),
                long_minutes: Default::default(),
                long_seconds: Default::default(),
                precision_horz: Default::default(),
                precision_vert: Default::default(),
                size: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant5Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant5Data {
            Default::default()
        }
    }

    ///Components of a NAPTR record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a NAPTR record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": {
    ///      "description": "Order.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": {
    ///      "description": "Preference.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": {
    ///      "description": "Regex.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "replacement": {
    ///      "description": "Replacement.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "selector": false,
    ///    "service": {
    ///      "description": "Service.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant6Data {
        ///Flags.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub order: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preference: ::std::option::Option<f64>,
        ///Regex.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub regex: ::std::option::Option<::std::string::String>,
        ///Replacement.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub replacement: ::std::option::Option<::std::string::String>,
        ///Service.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub service: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant6Data {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                order: Default::default(),
                preference: Default::default(),
                regex: Default::default(),
                replacement: Default::default(),
                service: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant6Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant6Data {
            Default::default()
        }
    }

    ///Components of a SMIMEA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SMIMEA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant7Data {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant7Data {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant7Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant7Data {
            Default::default()
        }
    }

    ///Components of a SRV record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SRV record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": {
    ///      "description": "The port of the service.",
    ///      "examples": [
    ///        8806
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "$ref": "#/components/schemas/dns-records_priority"
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "A valid hostname.",
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string",
    ///      "format": "hostname",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant8Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<DnsRecordsPriority>,
        ///A valid hostname.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant8Data {
        fn default() -> Self {
            Self {
                port: Default::default(),
                priority: Default::default(),
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant8Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant8Data {
            Default::default()
        }
    }

    ///Components of a SSHFP record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SSHFP record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        2
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": {
    ///      "description": "Fingerprint.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordBatchPutVariant1Variant9Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Fingerprint.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fingerprint: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordBatchPutVariant1Variant9Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                fingerprint: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordBatchPutVariant1Variant9Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordBatchPutVariant1Variant9Data {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-without-data"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordPatch {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<DnsRecordsDnsRecordWithoutData>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<DnsRecordsDnsRecordWithData>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordPatch {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordPatch {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordPatch {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordPost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-without-data"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordPost {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<DnsRecordsDnsRecordWithoutData>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<DnsRecordsDnsRecordWithData>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordPost {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordPost {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordPost {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "anyOf": [
    ///        {
    ///          "$ref":
    /// "#/components/schemas/dns-records_dns-record-without-data"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "created_on",
    ///        "id",
    ///        "meta",
    ///        "modified_on",
    ///        "proxiable"
    ///      ],
    ///      "properties": {
    ///        "comment_modified_on": {
    ///          "description": "When the record comment was last modified.
    /// Omitted if there is no comment.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2024-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "created_on": {
    ///          "description": "When the record was created.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2014-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        },
    ///        "meta": {
    ///          "description": "Extra Cloudflare-specific information about the
    /// record.",
    ///          "readOnly": true,
    ///          "type": "object",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "modified_on": {
    ///          "description": "When the record was last modified.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2014-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "proxiable": {
    ///          "description": "Whether the record can be proxied by Cloudflare
    /// or not.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            true
    ///          ],
    ///          "type": "boolean",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "tags_modified_on": {
    ///          "description": "When the record tags were last modified.
    /// Omitted if there are no tags.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2025-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "comment",
    ///    "content",
    ///    "data",
    ///    "name",
    ///    "proxied",
    ///    "settings",
    ///    "tags",
    ///    "ttl",
    ///    "type"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordResponse {
        Variant0(DnsRecordsDnsRecordResponseVariant0),
        Variant1(DnsRecordsDnsRecordResponseVariant1),
    }

    impl ::std::convert::From<DnsRecordsDnsRecordResponseVariant0> for DnsRecordsDnsRecordResponse {
        fn from(value: DnsRecordsDnsRecordResponseVariant0) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordResponseVariant1> for DnsRecordsDnsRecordResponse {
        fn from(value: DnsRecordsDnsRecordResponseVariant1) -> Self {
            Self::Variant1(value)
        }
    }

    ///`DnsRecordsDnsRecordResponseVariant1`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "created_on",
    ///        "id",
    ///        "meta",
    ///        "modified_on",
    ///        "proxiable"
    ///      ],
    ///      "properties": {
    ///        "comment_modified_on": {
    ///          "description": "When the record comment was last modified.
    /// Omitted if there is no comment.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2024-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "created_on": {
    ///          "description": "When the record was created.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2014-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        },
    ///        "meta": {
    ///          "description": "Extra Cloudflare-specific information about the
    /// record.",
    ///          "readOnly": true,
    ///          "type": "object",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "modified_on": {
    ///          "description": "When the record was last modified.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2014-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "proxiable": {
    ///          "description": "Whether the record can be proxied by Cloudflare
    /// or not.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            true
    ///          ],
    ///          "type": "boolean",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        },
    ///        "tags_modified_on": {
    ///          "description": "When the record tags were last modified.
    /// Omitted if there are no tags.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "2025-01-01T05:20:00.12345Z"
    ///          ],
    ///          "type": "string",
    ///          "format": "date-time",
    ///          "x-stainless-terraform-configurability": "computed"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "comment",
    ///            "content",
    ///            "data",
    ///            "name",
    ///            "proxied",
    ///            "settings",
    ///            "tags",
    ///            "ttl",
    ///            "type"
    ///          ]
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///        },
    ///        {
    ///          "not": {
    ///            "$ref":
    /// "#/components/schemas/dns-records_dns-record-without-data"
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "not": {
    ///        "allOf": [
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "comment",
    ///              "content",
    ///              "data",
    ///              "name",
    ///              "proxied",
    ///              "settings",
    ///              "tags",
    ///              "ttl",
    ///              "type"
    ///            ]
    ///          },
    ///          {
    ///            "$ref":
    /// "#/components/schemas/dns-records_dns-record-without-data"
    ///          },
    ///          {
    ///            "not": {
    ///              "$ref":
    /// "#/components/schemas/dns-records_dns-record-with-data"
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordResponseVariant1 {
        Variant0 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted CAA content. See 'data' to set CAA properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant0Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant0Type,
        },
        Variant1 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted CERT content. See 'data' to set CERT properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant1Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant1Type,
        },
        Variant2 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted DNSKEY content. See 'data' to set DNSKEY properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant2Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant2Type,
        },
        Variant3 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted DS content. See 'data' to set DS properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant3Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant3Type,
        },
        Variant4 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted HTTPS content. See 'data' to set HTTPS properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant4Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant4Type,
        },
        Variant5 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted LOC content. See 'data' to set LOC properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant5Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant5Type,
        },
        Variant6 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted NAPTR content. See 'data' to set NAPTR properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant6Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant6Type,
        },
        Variant7 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted SMIMEA content. See 'data' to set SMIMEA properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant7Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant7Type,
        },
        Variant8 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Priority, weight, port, and SRV target. See 'data' for setting
            /// the individual component values.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant8Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant8Type,
        },
        Variant9 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted SSHFP content. See 'data' to set SSHFP properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant9Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant9Type,
        },
        Variant10 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted SVCB content. See 'data' to set SVCB properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant10Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant10Type,
        },
        Variant11 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted TLSA content. See 'data' to set TLSA properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant11Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant11Type,
        },
        Variant12 {
            comment: DnsRecordsComment,
            ///When the record comment was last modified. Omitted if there is
            /// no comment.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ///Formatted URI content. See 'data' to set URI properties.
            content: ::serde_json::Value,
            ///When the record was created.
            created_on: ::chrono::DateTime<::chrono::offset::Utc>,
            data: DnsRecordsDnsRecordResponseVariant1Variant12Data,
            id: DnsRecordsIdentifier,
            ///Extra Cloudflare-specific information about the record.
            meta: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ///When the record was last modified.
            modified_on: ::chrono::DateTime<::chrono::offset::Utc>,
            name: DnsRecordsName,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            priority: ::std::option::Option<DnsRecordsPriority>,
            ///Whether the record can be proxied by Cloudflare or not.
            proxiable: bool,
            proxied: DnsRecordsProxied,
            settings: DnsRecordsSettings,
            tags: DnsRecordsTags,
            ///When the record tags were last modified. Omitted if there are no
            /// tags.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            tags_modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
            ttl: DnsRecordsTtl,
            ///Record type.
            #[serde(rename = "type")]
            type_: DnsRecordsDnsRecordResponseVariant1Variant12Type,
        },
    }

    ///Components of a CAA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CAA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags for the CAA record.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": {
    ///      "description": "Name of the property controlled by this record
    /// (e.g.: issue, issuewild, iodef).",
    ///      "examples": [
    ///        "issue"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value of the record. This field's semantics depend
    /// on the chosen tag.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant0Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        ///Name of the property controlled by this record (e.g.: issue,
        /// issuewild, iodef).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<::std::string::String>,
        ///Value of the record. This field's semantics depend on the chosen
        /// tag.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant0Data {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                tag: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant0Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant0Data {
            Default::default()
        }
    }

    ///Components of a SVCB record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SVCB record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant10Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant10Data {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant10Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant10Data {
            Default::default()
        }
    }

    ///Components of a TLSA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a TLSA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant11Data {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant11Data {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant11Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant11Data {
            Default::default()
        }
    }

    ///Components of a URI record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a URI record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "The record content.",
    ///      "examples": [
    ///        "http://example.com/example.html"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant12Data {
        ///The record content.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant12Data {
        fn default() -> Self {
            Self {
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant12Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant12Data {
            Default::default()
        }
    }

    ///Components of a CERT record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a CERT record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        8
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        9
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant1Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant1Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                certificate: Default::default(),
                key_tag: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant1Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant1Data {
            Default::default()
        }
    }

    ///Components of a DNSKEY record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DNSKEY record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": {
    ///      "description": "Protocol.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "public_key": {
    ///      "description": "Public Key.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant2Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub protocol: ::std::option::Option<f64>,
        ///Public Key.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant2Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                flags: Default::default(),
                protocol: Default::default(),
                public_key: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant2Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant2Data {
            Default::default()
        }
    }

    ///Components of a DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": {
    ///      "description": "Digest.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest_type": {
    ///      "description": "Digest Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant3Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Digest.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant3Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                digest: Default::default(),
                digest_type: Default::default(),
                key_tag: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant3Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant3Data {
            Default::default()
        }
    }

    ///Components of a HTTPS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a HTTPS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant4Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant4Data {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant4Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant4Data {
            Default::default()
        }
    }

    ///Components of a LOC record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a LOC record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": {
    ///      "description": "Altitude of location in meters.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 42849672.95,
    ///      "minimum": -100000.0,
    ///      "x-auditable": true
    ///    },
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": {
    ///      "description": "Degrees of latitude.",
    ///      "examples": [
    ///        37
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_direction": {
    ///      "description": "Latitude direction.",
    ///      "examples": [
    ///        "N"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "N",
    ///        "S"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "lat_minutes": {
    ///      "description": "Minutes of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_seconds": {
    ///      "description": "Seconds of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_degrees": {
    ///      "description": "Degrees of longitude.",
    ///      "examples": [
    ///        122
    ///      ],
    ///      "type": "number",
    ///      "maximum": 180.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_direction": {
    ///      "description": "Longitude direction.",
    ///      "examples": [
    ///        "W"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "E",
    ///        "W"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "long_minutes": {
    ///      "description": "Minutes of longitude.",
    ///      "examples": [
    ///        23
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_seconds": {
    ///      "description": "Seconds of longitude.",
    ///      "examples": [
    ///        35
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": {
    ///      "description": "Horizontal precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_vert": {
    ///      "description": "Vertical precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": {
    ///      "description": "Size of location in meters.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant5Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub altitude: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_degrees: ::std::option::Option<f64>,
        ///Latitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_direction:
            ::std::option::Option<DnsRecordsDnsRecordResponseVariant1Variant5DataLatDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_degrees: ::std::option::Option<f64>,
        ///Longitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_direction:
            ::std::option::Option<DnsRecordsDnsRecordResponseVariant1Variant5DataLongDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_horz: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_vert: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub size: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant5Data {
        fn default() -> Self {
            Self {
                altitude: Default::default(),
                lat_degrees: Default::default(),
                lat_direction: Default::default(),
                lat_minutes: Default::default(),
                lat_seconds: Default::default(),
                long_degrees: Default::default(),
                long_direction: Default::default(),
                long_minutes: Default::default(),
                long_seconds: Default::default(),
                precision_horz: Default::default(),
                precision_vert: Default::default(),
                size: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant5Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant5Data {
            Default::default()
        }
    }

    ///Components of a NAPTR record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a NAPTR record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": {
    ///      "description": "Order.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": {
    ///      "description": "Preference.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": {
    ///      "description": "Regex.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "replacement": {
    ///      "description": "Replacement.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "selector": false,
    ///    "service": {
    ///      "description": "Service.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant6Data {
        ///Flags.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub order: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preference: ::std::option::Option<f64>,
        ///Regex.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub regex: ::std::option::Option<::std::string::String>,
        ///Replacement.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub replacement: ::std::option::Option<::std::string::String>,
        ///Service.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub service: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant6Data {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                order: Default::default(),
                preference: Default::default(),
                regex: Default::default(),
                replacement: Default::default(),
                service: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant6Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant6Data {
            Default::default()
        }
    }

    ///Components of a SMIMEA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SMIMEA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": false,
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant7Data {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant7Data {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant7Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant7Data {
            Default::default()
        }
    }

    ///Components of a SRV record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SRV record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": false,
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": false,
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": {
    ///      "description": "The port of the service.",
    ///      "examples": [
    ///        8806
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": {
    ///      "$ref": "#/components/schemas/dns-records_priority"
    ///    },
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": {
    ///      "description": "A valid hostname.",
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string",
    ///      "format": "hostname",
    ///      "x-auditable": true
    ///    },
    ///    "type": false,
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant8Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<DnsRecordsPriority>,
        ///A valid hostname.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant8Data {
        fn default() -> Self {
            Self {
                port: Default::default(),
                priority: Default::default(),
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant8Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant8Data {
            Default::default()
        }
    }

    ///Components of a SSHFP record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SSHFP record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        2
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "altitude": false,
    ///    "certificate": false,
    ///    "digest": false,
    ///    "digest_type": false,
    ///    "fingerprint": {
    ///      "description": "Fingerprint.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "flags": false,
    ///    "key_tag": false,
    ///    "lat_degrees": false,
    ///    "lat_direction": false,
    ///    "lat_minutes": false,
    ///    "lat_seconds": false,
    ///    "long_degrees": false,
    ///    "long_direction": false,
    ///    "long_minutes": false,
    ///    "long_seconds": false,
    ///    "matching_type": false,
    ///    "order": false,
    ///    "port": false,
    ///    "precision_horz": false,
    ///    "precision_vert": false,
    ///    "preference": false,
    ///    "priority": false,
    ///    "protocol": false,
    ///    "public_key": false,
    ///    "regex": false,
    ///    "replacement": false,
    ///    "selector": false,
    ///    "service": false,
    ///    "size": false,
    ///    "tag": false,
    ///    "target": false,
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": false,
    ///    "value": false,
    ///    "weight": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordResponseVariant1Variant9Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Fingerprint.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fingerprint: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordResponseVariant1Variant9Data {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                fingerprint: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordResponseVariant1Variant9Data {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordResponseVariant1Variant9Data {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordScanBatchAccept`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-patch"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsDnsRecordScanBatchAccept(pub DnsRecordsDnsRecordPatch);

    impl ::std::ops::Deref for DnsRecordsDnsRecordScanBatchAccept {
        type Target = DnsRecordsDnsRecordPatch;
        fn deref(&self) -> &DnsRecordsDnsRecordPatch {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordScanBatchAccept> for DnsRecordsDnsRecordPatch {
        fn from(value: DnsRecordsDnsRecordScanBatchAccept) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordPatch> for DnsRecordsDnsRecordScanBatchAccept {
        fn from(value: DnsRecordsDnsRecordPatch) -> Self {
            Self(value)
        }
    }

    ///`DnsRecordsDnsRecordScanBatchReject`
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
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-records_identifier"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "id"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordScanBatchReject {
        pub id: DnsRecordsIdentifier,
    }

    impl DnsRecordsDnsRecordScanBatchReject {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordScanBatchReject {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordSharedFields`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "comment": {
    ///      "$ref": "#/components/schemas/dns-records_comment"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/dns-records_name"
    ///    },
    ///    "proxied": {
    ///      "$ref": "#/components/schemas/dns-records_proxied"
    ///    },
    ///    "settings": {
    ///      "$ref": "#/components/schemas/dns-records_settings"
    ///    },
    ///    "tags": {
    ///      "$ref": "#/components/schemas/dns-records_tags"
    ///    },
    ///    "ttl": {
    ///      "$ref": "#/components/schemas/dns-records_ttl"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordSharedFields {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordSharedFields {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordSharedFields {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordSharedFields {
            Default::default()
        }
    }

    ///`DnsRecordsDnsRecordWithData`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_CAARecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_CERTRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_DNSKEYRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_DSRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_HTTPSRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_LOCRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_NAPTRRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_SMIMEARecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_SRVRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_SSHFPRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_SVCBRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_TLSARecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_URIRecord"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordWithData {
        CaaRecord(DnsRecordsCaaRecord),
        CertRecord(DnsRecordsCertRecord),
        DnskeyRecord(DnsRecordsDnskeyRecord),
        DsRecord(DnsRecordsDsRecord),
        HttpsRecord(DnsRecordsHttpsRecord),
        LocRecord(DnsRecordsLocRecord),
        NaptrRecord(DnsRecordsNaptrRecord),
        SmimeaRecord(DnsRecordsSmimeaRecord),
        SrvRecord(DnsRecordsSrvRecord),
        SshfpRecord(DnsRecordsSshfpRecord),
        SvcbRecord(DnsRecordsSvcbRecord),
        TlsaRecord(DnsRecordsTlsaRecord),
        UriRecord(DnsRecordsUriRecord),
    }

    impl ::std::convert::From<DnsRecordsCaaRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsCaaRecord) -> Self {
            Self::CaaRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsCertRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsCertRecord) -> Self {
            Self::CertRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsDnskeyRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsDnskeyRecord) -> Self {
            Self::DnskeyRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsDsRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsDsRecord) -> Self {
            Self::DsRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsHttpsRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsHttpsRecord) -> Self {
            Self::HttpsRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsLocRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsLocRecord) -> Self {
            Self::LocRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsNaptrRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsNaptrRecord) -> Self {
            Self::NaptrRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsSmimeaRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsSmimeaRecord) -> Self {
            Self::SmimeaRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsSrvRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsSrvRecord) -> Self {
            Self::SrvRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsSshfpRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsSshfpRecord) -> Self {
            Self::SshfpRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsSvcbRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsSvcbRecord) -> Self {
            Self::SvcbRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsTlsaRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsTlsaRecord) -> Self {
            Self::TlsaRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsUriRecord> for DnsRecordsDnsRecordWithData {
        fn from(value: DnsRecordsUriRecord) -> Self {
            Self::UriRecord(value)
        }
    }

    ///`DnsRecordsDnsRecordWithoutData`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_ARecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_AAAARecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_CNAMERecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_MXRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_NSRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_OPENPGPKEYRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_PTRRecord"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_TXTRecord"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DnsRecordsDnsRecordWithoutData {
        ARecord(DnsRecordsARecord),
        AaaaRecord(DnsRecordsAaaaRecord),
        CnameRecord(DnsRecordsCnameRecord),
        MxRecord(DnsRecordsMxRecord),
        NsRecord(DnsRecordsNsRecord),
        OpenpgpkeyRecord(DnsRecordsOpenpgpkeyRecord),
        PtrRecord(DnsRecordsPtrRecord),
        TxtRecord(DnsRecordsTxtRecord),
    }

    impl ::std::convert::From<DnsRecordsARecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsARecord) -> Self {
            Self::ARecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsAaaaRecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsAaaaRecord) -> Self {
            Self::AaaaRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsCnameRecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsCnameRecord) -> Self {
            Self::CnameRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsMxRecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsMxRecord) -> Self {
            Self::MxRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsNsRecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsNsRecord) -> Self {
            Self::NsRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsOpenpgpkeyRecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsOpenpgpkeyRecord) -> Self {
            Self::OpenpgpkeyRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsPtrRecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsPtrRecord) -> Self {
            Self::PtrRecord(value)
        }
    }

    impl ::std::convert::From<DnsRecordsTxtRecord> for DnsRecordsDnsRecordWithoutData {
        fn from(value: DnsRecordsTxtRecord) -> Self {
            Self::TxtRecord(value)
        }
    }

    ///`DnsRecordsDnsResponseAccountUsage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "internal_record_quota": {
    ///              "description": "Maximum number of DNS records allowed
    /// across all internal zones in the account. Only present if internal DNS
    /// is enabled.",
    ///              "examples": [
    ///                1000000.0
    ///              ],
    ///              "type": [
    ///                "integer",
    ///                "null"
    ///              ],
    ///              "minimum": 0.0
    ///            },
    ///            "internal_record_usage": {
    ///              "description": "Current number of DNS records across all
    /// internal zones in the account. Only present if internal DNS is
    /// enabled.",
    ///              "examples": [
    ///                5000
    ///              ],
    ///              "type": [
    ///                "integer",
    ///                "null"
    ///              ],
    ///              "minimum": 0.0
    ///            },
    ///            "record_quota": {
    ///              "description": "Maximum number of DNS records allowed
    /// across all public zones in the account. Null if using zone-level
    /// quota.",
    ///              "examples": [
    ///                1000000.0
    ///              ],
    ///              "type": [
    ///                "integer",
    ///                "null"
    ///              ],
    ///              "minimum": 0.0
    ///            },
    ///            "record_usage": {
    ///              "description": "Current number of DNS records across all
    /// public zones in the account.",
    ///              "examples": [
    ///                5000
    ///              ],
    ///              "type": "integer",
    ///              "minimum": 0.0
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
    pub struct DnsRecordsDnsResponseAccountUsage {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsRecordsDnsResponseAccountUsageResult>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsDnsResponseAccountUsage {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseAccountUsage {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseAccountUsageResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "internal_record_quota": {
    ///      "description": "Maximum number of DNS records allowed across all
    /// internal zones in the account. Only present if internal DNS is
    /// enabled.",
    ///      "examples": [
    ///        1000000.0
    ///      ],
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0
    ///    },
    ///    "internal_record_usage": {
    ///      "description": "Current number of DNS records across all internal
    /// zones in the account. Only present if internal DNS is enabled.",
    ///      "examples": [
    ///        5000
    ///      ],
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0
    ///    },
    ///    "record_quota": {
    ///      "description": "Maximum number of DNS records allowed across all
    /// public zones in the account. Null if using zone-level quota.",
    ///      "examples": [
    ///        1000000.0
    ///      ],
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0
    ///    },
    ///    "record_usage": {
    ///      "description": "Current number of DNS records across all public
    /// zones in the account.",
    ///      "examples": [
    ///        5000
    ///      ],
    ///      "type": "integer",
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseAccountUsageResult {
        ///Maximum number of DNS records allowed across all internal zones in
        /// the account. Only present if internal DNS is enabled.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub internal_record_quota: ::std::option::Option<u64>,
        ///Current number of DNS records across all internal zones in the
        /// account. Only present if internal DNS is enabled.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub internal_record_usage: ::std::option::Option<u64>,
        ///Maximum number of DNS records allowed across all public zones in the
        /// account. Null if using zone-level quota.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub record_quota: ::std::option::Option<u64>,
        ///Current number of DNS records across all public zones in the
        /// account.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub record_usage: ::std::option::Option<u64>,
    }

    impl ::std::default::Default for DnsRecordsDnsResponseAccountUsageResult {
        fn default() -> Self {
            Self {
                internal_record_quota: Default::default(),
                internal_record_usage: Default::default(),
                record_quota: Default::default(),
                record_usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsResponseAccountUsageResult {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseAccountUsageResult {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseBatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/dns-records_dns-response-batch-object"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseBatch {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsRecordsDnsResponseBatchObject>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsDnsResponseBatch {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseBatch {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseBatchObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "deletes": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-response"
    ///      }
    ///    },
    ///    "patches": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-response"
    ///      }
    ///    },
    ///    "posts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-response"
    ///      }
    ///    },
    ///    "puts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-response"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseBatchObject {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub deletes: ::std::vec::Vec<DnsRecordsDnsRecordResponse>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub patches: ::std::vec::Vec<DnsRecordsDnsRecordResponse>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub posts: ::std::vec::Vec<DnsRecordsDnsRecordResponse>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub puts: ::std::vec::Vec<DnsRecordsDnsRecordResponse>,
    }

    impl ::std::default::Default for DnsRecordsDnsResponseBatchObject {
        fn default() -> Self {
            Self {
                deletes: Default::default(),
                patches: Default::default(),
                posts: Default::default(),
                puts: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsResponseBatchObject {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseBatchObject {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref":
    /// "#/components/schemas/dns-records_dns-record-response"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseCollection {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<DnsRecordsDnsRecordResponse>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsRecordsDnsResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsDnsResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseCollection {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseCollectionResultInfo`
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
    pub struct DnsRecordsDnsResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseImportScan`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "recs_added": {
    ///              "description": "Number of DNS records added.",
    ///              "examples": [
    ///                5
    ///              ],
    ///              "type": "number"
    ///            },
    ///            "total_records_parsed": {
    ///              "description": "Total number of DNS records parsed.",
    ///              "examples": [
    ///                5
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
    pub struct DnsRecordsDnsResponseImportScan {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsRecordsDnsResponseImportScanResult>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsDnsResponseImportScan {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseImportScan {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseImportScanResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "recs_added": {
    ///      "description": "Number of DNS records added.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "total_records_parsed": {
    ///      "description": "Total number of DNS records parsed.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseImportScanResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub recs_added: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_records_parsed: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDnsResponseImportScanResult {
        fn default() -> Self {
            Self {
                recs_added: Default::default(),
                total_records_parsed: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsResponseImportScanResult {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseImportScanResult {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseReviewScan`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/dns-records_dns-response-review-scan-object"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseReviewScan {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsRecordsDnsResponseReviewScanObject>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsDnsResponseReviewScan {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseReviewScan {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseReviewScanObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "accepts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-response"
    ///      }
    ///    },
    ///    "rejects": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_identifier"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseReviewScanObject {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub accepts: ::std::vec::Vec<DnsRecordsDnsRecordResponse>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub rejects: ::std::vec::Vec<DnsRecordsIdentifier>,
    }

    impl ::std::default::Default for DnsRecordsDnsResponseReviewScanObject {
        fn default() -> Self {
            Self {
                accepts: Default::default(),
                rejects: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsResponseReviewScanObject {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseReviewScanObject {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/dns-records_dns-record-response"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseSingle {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsRecordsDnsRecordResponse>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsDnsResponseSingle {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseSingle {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseTriggerScan`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-single"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsDnsResponseTriggerScan(pub DnsRecordsApiResponseSingle);

    impl ::std::ops::Deref for DnsRecordsDnsResponseTriggerScan {
        type Target = DnsRecordsApiResponseSingle;
        fn deref(&self) -> &DnsRecordsApiResponseSingle {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsDnsResponseTriggerScan> for DnsRecordsApiResponseSingle {
        fn from(value: DnsRecordsDnsResponseTriggerScan) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsRecordsApiResponseSingle> for DnsRecordsDnsResponseTriggerScan {
        fn from(value: DnsRecordsApiResponseSingle) -> Self {
            Self(value)
        }
    }

    ///`DnsRecordsDnsResponseZoneUsage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "record_quota": {
    ///              "description": "Maximum number of DNS records allowed for
    /// the zone. Null if using account-level quota.",
    ///              "examples": [
    ///                200
    ///              ],
    ///              "type": [
    ///                "integer",
    ///                "null"
    ///              ],
    ///              "minimum": 0.0
    ///            },
    ///            "record_usage": {
    ///              "description": "Current number of DNS records in the
    /// zone.",
    ///              "examples": [
    ///                150
    ///              ],
    ///              "type": "integer",
    ///              "minimum": 0.0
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
    pub struct DnsRecordsDnsResponseZoneUsage {
        pub errors: DnsRecordsMessages,
        pub messages: DnsRecordsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsRecordsDnsResponseZoneUsageResult>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsRecordsDnsResponseZoneUsage {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseZoneUsage {
            Default::default()
        }
    }

    ///`DnsRecordsDnsResponseZoneUsageResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "record_quota": {
    ///      "description": "Maximum number of DNS records allowed for the zone.
    /// Null if using account-level quota.",
    ///      "examples": [
    ///        200
    ///      ],
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0
    ///    },
    ///    "record_usage": {
    ///      "description": "Current number of DNS records in the zone.",
    ///      "examples": [
    ///        150
    ///      ],
    ///      "type": "integer",
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsResponseZoneUsageResult {
        ///Maximum number of DNS records allowed for the zone. Null if using
        /// account-level quota.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub record_quota: ::std::option::Option<u64>,
        ///Current number of DNS records in the zone.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub record_usage: ::std::option::Option<u64>,
    }

    impl ::std::default::Default for DnsRecordsDnsResponseZoneUsageResult {
        fn default() -> Self {
            Self {
                record_quota: Default::default(),
                record_usage: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsResponseZoneUsageResult {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsResponseZoneUsageResult {
            Default::default()
        }
    }

    ///`DnsRecordsDnskeyRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "DNSKEY Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted DNSKEY content. See 'data' to set
    /// DNSKEY properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a DNSKEY record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "algorithm": {
    ///              "description": "Algorithm.",
    ///              "examples": [
    ///                5
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "flags": {
    ///              "description": "Flags.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "protocol": {
    ///              "description": "Protocol.",
    ///              "examples": [
    ///                3
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "public_key": {
    ///              "description": "Public Key.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "DNSKEY"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "DNSKEY"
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
    pub struct DnsRecordsDnskeyRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted DNSKEY content. See 'data' to set DNSKEY properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsDnskeyRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsDnskeyRecordType>,
    }

    impl ::std::default::Default for DnsRecordsDnskeyRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDnskeyRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnskeyRecord {
            Default::default()
        }
    }

    ///Components of a DNSKEY record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DNSKEY record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "protocol": {
    ///      "description": "Protocol.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "public_key": {
    ///      "description": "Public Key.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnskeyRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub protocol: ::std::option::Option<f64>,
        ///Public Key.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsDnskeyRecordData {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                flags: Default::default(),
                protocol: Default::default(),
                public_key: Default::default(),
            }
        }
    }

    impl DnsRecordsDnskeyRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnskeyRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsDsRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "DS Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted DS content. See 'data' to set DS
    /// properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a DS record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "algorithm": {
    ///              "description": "Algorithm.",
    ///              "examples": [
    ///                3
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "digest": {
    ///              "description": "Digest.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "digest_type": {
    ///              "description": "Digest Type.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "key_tag": {
    ///              "description": "Key Tag.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "DS"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "DS"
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
    pub struct DnsRecordsDsRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted DS content. See 'data' to set DS properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsDsRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsDsRecordType>,
    }

    impl ::std::default::Default for DnsRecordsDsRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsDsRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsDsRecord {
            Default::default()
        }
    }

    ///Components of a DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a DS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "digest": {
    ///      "description": "Digest.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "digest_type": {
    ///      "description": "Digest Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "key_tag": {
    ///      "description": "Key Tag.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDsRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Digest.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsDsRecordData {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                digest: Default::default(),
                digest_type: Default::default(),
                key_tag: Default::default(),
            }
        }
    }

    impl DnsRecordsDsRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsDsRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsHttpsRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "HTTPS Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted HTTPS content. See 'data' to set
    /// HTTPS properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a HTTPS record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "priority": {
    ///              "description": "Priority.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "target": {
    ///              "description": "Target.",
    ///              "examples": [
    ///                "."
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "value": {
    ///              "description": "Value.",
    ///              "examples": [
    ///                "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "HTTPS"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "HTTPS"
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
    pub struct DnsRecordsHttpsRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted HTTPS content. See 'data' to set HTTPS properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsHttpsRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsHttpsRecordType>,
    }

    impl ::std::default::Default for DnsRecordsHttpsRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsHttpsRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsHttpsRecord {
            Default::default()
        }
    }

    ///Components of a HTTPS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a HTTPS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsHttpsRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsHttpsRecordData {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsHttpsRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsHttpsRecordData {
            Default::default()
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
    pub struct DnsRecordsIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsRecordsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsIdentifier> for ::std::string::String {
        fn from(value: DnsRecordsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsRecordsIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsRecordsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsRecordsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsRecordsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsRecordsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DnsRecordsLocRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "LOC Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted LOC content. See 'data' to set LOC
    /// properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a LOC record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "altitude": {
    ///              "description": "Altitude of location in meters.",
    ///              "examples": [
    ///                0
    ///              ],
    ///              "type": "number",
    ///              "maximum": 42849672.95,
    ///              "minimum": -100000.0,
    ///              "x-auditable": true
    ///            },
    ///            "lat_degrees": {
    ///              "description": "Degrees of latitude.",
    ///              "examples": [
    ///                37
    ///              ],
    ///              "type": "number",
    ///              "maximum": 90.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "lat_direction": {
    ///              "description": "Latitude direction.",
    ///              "examples": [
    ///                "N"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "N",
    ///                "S"
    ///              ],
    ///              "x-auditable": true
    ///            },
    ///            "lat_minutes": {
    ///              "description": "Minutes of latitude.",
    ///              "examples": [
    ///                46
    ///              ],
    ///              "type": "number",
    ///              "maximum": 59.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "lat_seconds": {
    ///              "description": "Seconds of latitude.",
    ///              "examples": [
    ///                46
    ///              ],
    ///              "type": "number",
    ///              "maximum": 59.999,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "long_degrees": {
    ///              "description": "Degrees of longitude.",
    ///              "examples": [
    ///                122
    ///              ],
    ///              "type": "number",
    ///              "maximum": 180.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "long_direction": {
    ///              "description": "Longitude direction.",
    ///              "examples": [
    ///                "W"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "E",
    ///                "W"
    ///              ],
    ///              "x-auditable": true
    ///            },
    ///            "long_minutes": {
    ///              "description": "Minutes of longitude.",
    ///              "examples": [
    ///                23
    ///              ],
    ///              "type": "number",
    ///              "maximum": 59.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "long_seconds": {
    ///              "description": "Seconds of longitude.",
    ///              "examples": [
    ///                35
    ///              ],
    ///              "type": "number",
    ///              "maximum": 59.999,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "precision_horz": {
    ///              "description": "Horizontal precision of location.",
    ///              "examples": [
    ///                0
    ///              ],
    ///              "type": "number",
    ///              "maximum": 90000000.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "precision_vert": {
    ///              "description": "Vertical precision of location.",
    ///              "examples": [
    ///                0
    ///              ],
    ///              "type": "number",
    ///              "maximum": 90000000.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "size": {
    ///              "description": "Size of location in meters.",
    ///              "examples": [
    ///                100
    ///              ],
    ///              "type": "number",
    ///              "maximum": 90000000.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "LOC"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "LOC"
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
    pub struct DnsRecordsLocRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted LOC content. See 'data' to set LOC properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsLocRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsLocRecordType>,
    }

    impl ::std::default::Default for DnsRecordsLocRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsLocRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsLocRecord {
            Default::default()
        }
    }

    ///Components of a LOC record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a LOC record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "altitude": {
    ///      "description": "Altitude of location in meters.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 42849672.95,
    ///      "minimum": -100000.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_degrees": {
    ///      "description": "Degrees of latitude.",
    ///      "examples": [
    ///        37
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_direction": {
    ///      "description": "Latitude direction.",
    ///      "examples": [
    ///        "N"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "N",
    ///        "S"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "lat_minutes": {
    ///      "description": "Minutes of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "lat_seconds": {
    ///      "description": "Seconds of latitude.",
    ///      "examples": [
    ///        46
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_degrees": {
    ///      "description": "Degrees of longitude.",
    ///      "examples": [
    ///        122
    ///      ],
    ///      "type": "number",
    ///      "maximum": 180.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_direction": {
    ///      "description": "Longitude direction.",
    ///      "examples": [
    ///        "W"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "E",
    ///        "W"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "long_minutes": {
    ///      "description": "Minutes of longitude.",
    ///      "examples": [
    ///        23
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "long_seconds": {
    ///      "description": "Seconds of longitude.",
    ///      "examples": [
    ///        35
    ///      ],
    ///      "type": "number",
    ///      "maximum": 59.999,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_horz": {
    ///      "description": "Horizontal precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "precision_vert": {
    ///      "description": "Vertical precision of location.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "size": {
    ///      "description": "Size of location in meters.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 90000000.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsLocRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub altitude: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_degrees: ::std::option::Option<f64>,
        ///Latitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_direction: ::std::option::Option<DnsRecordsLocRecordDataLatDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lat_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_degrees: ::std::option::Option<f64>,
        ///Longitude direction.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_direction: ::std::option::Option<DnsRecordsLocRecordDataLongDirection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_minutes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub long_seconds: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_horz: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precision_vert: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub size: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsLocRecordData {
        fn default() -> Self {
            Self {
                altitude: Default::default(),
                lat_degrees: Default::default(),
                lat_direction: Default::default(),
                lat_minutes: Default::default(),
                lat_seconds: Default::default(),
                long_degrees: Default::default(),
                long_direction: Default::default(),
                long_minutes: Default::default(),
                long_seconds: Default::default(),
                precision_horz: Default::default(),
                precision_vert: Default::default(),
                size: Default::default(),
            }
        }
    }

    impl DnsRecordsLocRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsLocRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsMessages`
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
    pub struct DnsRecordsMessages(pub ::std::vec::Vec<DnsRecordsMessagesItem>);

    impl ::std::ops::Deref for DnsRecordsMessages {
        type Target = ::std::vec::Vec<DnsRecordsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsRecordsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsMessages> for ::std::vec::Vec<DnsRecordsMessagesItem> {
        fn from(value: DnsRecordsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsRecordsMessagesItem>> for DnsRecordsMessages {
        fn from(value: ::std::vec::Vec<DnsRecordsMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsRecordsMessagesItem`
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
    pub struct DnsRecordsMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsRecordsMessagesItemSource>,
    }

    impl DnsRecordsMessagesItem {
        pub fn builder() -> crate::dns::builder::DnsRecordsMessagesItem {
            Default::default()
        }
    }

    ///`DnsRecordsMessagesItemSource`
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
    pub struct DnsRecordsMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsRecordsMessagesItemSource {
        pub fn builder() -> crate::dns::builder::DnsRecordsMessagesItemSource {
            Default::default()
        }
    }

    ///`DnsRecordsMxRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "MX Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "A valid mail server hostname."
    ///        },
    ///        "priority": {
    ///          "$ref": "#/components/schemas/dns-records_priority"
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "MX"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "MX"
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
    pub struct DnsRecordsMxRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///A valid mail server hostname.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<DnsRecordsPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsMxRecordType>,
    }

    impl ::std::default::Default for DnsRecordsMxRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                priority: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsMxRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsMxRecord {
            Default::default()
        }
    }

    ///Complete DNS record name, including the zone name, in Punycode.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Complete DNS record name, including the zone name, in
    /// Punycode.",
    ///  "examples": [
    ///    "example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 255,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct DnsRecordsName(::std::string::String);

    impl ::std::ops::Deref for DnsRecordsName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsName> for ::std::string::String {
        fn from(value: DnsRecordsName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsRecordsName {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 255usize {
                return Err("longer than 255 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsRecordsName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsRecordsName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsRecordsName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsRecordsName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DnsRecordsNaptrRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "NAPTR Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted NAPTR content. See 'data' to set
    /// NAPTR properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a NAPTR record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "flags": {
    ///              "description": "Flags.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "order": {
    ///              "description": "Order.",
    ///              "examples": [
    ///                100
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "preference": {
    ///              "description": "Preference.",
    ///              "examples": [
    ///                10
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "regex": {
    ///              "description": "Regex.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "replacement": {
    ///              "description": "Replacement.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "service": {
    ///              "description": "Service.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "NAPTR"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "NAPTR"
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
    pub struct DnsRecordsNaptrRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted NAPTR content. See 'data' to set NAPTR properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsNaptrRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsNaptrRecordType>,
    }

    impl ::std::default::Default for DnsRecordsNaptrRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsNaptrRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsNaptrRecord {
            Default::default()
        }
    }

    ///Components of a NAPTR record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a NAPTR record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "flags": {
    ///      "description": "Flags.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "order": {
    ///      "description": "Order.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "preference": {
    ///      "description": "Preference.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "regex": {
    ///      "description": "Regex.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "replacement": {
    ///      "description": "Replacement.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "service": {
    ///      "description": "Service.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsNaptrRecordData {
        ///Flags.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub order: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preference: ::std::option::Option<f64>,
        ///Regex.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub regex: ::std::option::Option<::std::string::String>,
        ///Replacement.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub replacement: ::std::option::Option<::std::string::String>,
        ///Service.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub service: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsNaptrRecordData {
        fn default() -> Self {
            Self {
                flags: Default::default(),
                order: Default::default(),
                preference: Default::default(),
                regex: Default::default(),
                replacement: Default::default(),
                service: Default::default(),
            }
        }
    }

    impl DnsRecordsNaptrRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsNaptrRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsNsRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "NS Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "A valid name server host name."
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "NS"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "NS"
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
    pub struct DnsRecordsNsRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///A valid name server host name.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsNsRecordType>,
    }

    impl ::std::default::Default for DnsRecordsNsRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsNsRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsNsRecord {
            Default::default()
        }
    }

    ///`DnsRecordsOpenpgpkeyRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "OPENPGPKEY Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "A single Base64-encoded OpenPGP Transferable
    /// Public Key (RFC 4880 Section 11.1)"
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "OPENPGPKEY"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "OPENPGPKEY"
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
    pub struct DnsRecordsOpenpgpkeyRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///A single Base64-encoded OpenPGP Transferable Public Key (RFC 4880
        /// Section 11.1)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsOpenpgpkeyRecordType>,
    }

    impl ::std::default::Default for DnsRecordsOpenpgpkeyRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsOpenpgpkeyRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsOpenpgpkeyRecord {
            Default::default()
        }
    }

    ///`DnsRecordsPriority`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Required for MX, SRV and URI records; unused by other
    /// record types. Records with lower priorities are preferred.",
    ///  "examples": [
    ///    10
    ///  ],
    ///  "type": "number",
    ///  "maximum": 65535.0,
    ///  "minimum": 0.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsPriority(pub f64);

    impl ::std::ops::Deref for DnsRecordsPriority {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsPriority> for f64 {
        fn from(value: DnsRecordsPriority) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsRecordsPriority {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsRecordsPriority {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsRecordsPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsRecordsPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsRecordsPriority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsRecordsPtrRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "PTR Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Domain name pointing to the address."
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "PTR"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "PTR"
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
    pub struct DnsRecordsPtrRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Domain name pointing to the address.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsPtrRecordType>,
    }

    impl ::std::default::Default for DnsRecordsPtrRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsPtrRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsPtrRecord {
            Default::default()
        }
    }

    ///Settings for the DNS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Settings for the DNS record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "ipv4_only": {
    ///      "description": "When enabled, only A records will be generated, and
    /// AAAA records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "ipv6_only": {
    ///      "description": "When enabled, only AAAA records will be generated,
    /// and A records will not be created. This setting is intended for
    /// exceptional cases. Note that this option only applies to proxied records
    /// and it has no effect on whether Cloudflare communicates with the origin
    /// using IPv4 or IPv6.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsSettings {
        ///When enabled, only A records will be generated, and AAAA records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv4_only: ::std::option::Option<bool>,
        ///When enabled, only AAAA records will be generated, and A records
        /// will not be created. This setting is intended for exceptional cases.
        /// Note that this option only applies to proxied records and it has no
        /// effect on whether Cloudflare communicates with the origin using IPv4
        /// or IPv6.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv6_only: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for DnsRecordsSettings {
        fn default() -> Self {
            Self {
                ipv4_only: Default::default(),
                ipv6_only: Default::default(),
            }
        }
    }

    impl DnsRecordsSettings {
        pub fn builder() -> crate::dns::builder::DnsRecordsSettings {
            Default::default()
        }
    }

    ///`DnsRecordsSmimeaRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "SMIMEA Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted SMIMEA content. See 'data' to set
    /// SMIMEA properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a SMIMEA record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "certificate": {
    ///              "description": "Certificate.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "matching_type": {
    ///              "description": "Matching Type.",
    ///              "examples": [
    ///                0
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "selector": {
    ///              "description": "Selector.",
    ///              "examples": [
    ///                0
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "usage": {
    ///              "description": "Usage.",
    ///              "examples": [
    ///                3
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "SMIMEA"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "SMIMEA"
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
    pub struct DnsRecordsSmimeaRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted SMIMEA content. See 'data' to set SMIMEA properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsSmimeaRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsSmimeaRecordType>,
    }

    impl ::std::default::Default for DnsRecordsSmimeaRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsSmimeaRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsSmimeaRecord {
            Default::default()
        }
    }

    ///Components of a SMIMEA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SMIMEA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        3
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsSmimeaRecordData {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsSmimeaRecordData {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsSmimeaRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsSmimeaRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsSrvRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "SRV Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Priority, weight, port, and SRV target. See
    /// 'data' for setting the individual component values."
    ///        },
    ///        "data": {
    ///          "description": "Components of a SRV record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "port": {
    ///              "description": "The port of the service.",
    ///              "examples": [
    ///                8806
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "priority": {
    ///              "$ref": "#/components/schemas/dns-records_priority"
    ///            },
    ///            "target": {
    ///              "description": "A valid hostname.",
    ///              "examples": [
    ///                "example.com"
    ///              ],
    ///              "type": "string",
    ///              "format": "hostname",
    ///              "x-auditable": true
    ///            },
    ///            "weight": {
    ///              "description": "The record weight.",
    ///              "examples": [
    ///                5
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "SRV"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "SRV"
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
    pub struct DnsRecordsSrvRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Priority, weight, port, and SRV target. See 'data' for setting the
        /// individual component values.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsSrvRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsSrvRecordType>,
    }

    impl ::std::default::Default for DnsRecordsSrvRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsSrvRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsSrvRecord {
            Default::default()
        }
    }

    ///Components of a SRV record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SRV record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "port": {
    ///      "description": "The port of the service.",
    ///      "examples": [
    ///        8806
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/dns-records_priority"
    ///    },
    ///    "target": {
    ///      "description": "A valid hostname.",
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string",
    ///      "format": "hostname",
    ///      "x-auditable": true
    ///    },
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsSrvRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<DnsRecordsPriority>,
        ///A valid hostname.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsSrvRecordData {
        fn default() -> Self {
            Self {
                port: Default::default(),
                priority: Default::default(),
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsSrvRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsSrvRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsSshfpRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "SSHFP Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted SSHFP content. See 'data' to set
    /// SSHFP properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a SSHFP record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "algorithm": {
    ///              "description": "Algorithm.",
    ///              "examples": [
    ///                2
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "fingerprint": {
    ///              "description": "Fingerprint.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "type": {
    ///              "description": "Type.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "SSHFP"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "SSHFP"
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
    pub struct DnsRecordsSshfpRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted SSHFP content. See 'data' to set SSHFP properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsSshfpRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsSshfpRecordType>,
    }

    impl ::std::default::Default for DnsRecordsSshfpRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsSshfpRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsSshfpRecord {
            Default::default()
        }
    }

    ///Components of a SSHFP record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SSHFP record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "description": "Algorithm.",
    ///      "examples": [
    ///        2
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "fingerprint": {
    ///      "description": "Fingerprint.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsSshfpRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<f64>,
        ///Fingerprint.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fingerprint: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsSshfpRecordData {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                fingerprint: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsSshfpRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsSshfpRecordData {
            Default::default()
        }
    }

    ///`DnsRecordsSvcbRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "SVCB Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted SVCB content. See 'data' to set SVCB
    /// properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a SVCB record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "priority": {
    ///              "description": "Priority.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "target": {
    ///              "description": "Target.",
    ///              "examples": [
    ///                "."
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "value": {
    ///              "description": "Value.",
    ///              "examples": [
    ///                "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "SVCB"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "SVCB"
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
    pub struct DnsRecordsSvcbRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted SVCB content. See 'data' to set SVCB properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsSvcbRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsSvcbRecordType>,
    }

    impl ::std::default::Default for DnsRecordsSvcbRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsSvcbRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsSvcbRecord {
            Default::default()
        }
    }

    ///Components of a SVCB record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a SVCB record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "target": {
    ///      "description": "Target.",
    ///      "examples": [
    ///        "."
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "description": "Value.",
    ///      "examples": [
    ///        "alpn=\"h3,h2\" ipv4hint=\"127.0.0.1\" ipv6hint=\"::1\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsSvcbRecordData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Target.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///Value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsRecordsSvcbRecordData {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl DnsRecordsSvcbRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsSvcbRecordData {
            Default::default()
        }
    }

    ///Custom tags for the DNS record. This field has no effect on DNS
    /// responses.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Custom tags for the DNS record. This field has no
    /// effect on DNS responses.",
    ///  "type": "array",
    ///  "items": {
    ///    "description": "Individual tag of the form name:value (the name must
    /// consist of only letters, numbers, underscores and hyphens)",
    ///    "examples": [
    ///      "owner:dns-team"
    ///    ],
    ///    "type": "string",
    ///    "x-auditable": true
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsTags(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for DnsRecordsTags {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsTags> for ::std::vec::Vec<::std::string::String> {
        fn from(value: DnsRecordsTags) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for DnsRecordsTags {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnsRecordsTlsaRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "TLSA Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted TLSA content. See 'data' to set TLSA
    /// properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a TLSA record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "certificate": {
    ///              "description": "Certificate.",
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "matching_type": {
    ///              "description": "Matching Type.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "selector": {
    ///              "description": "Selector.",
    ///              "examples": [
    ///                0
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            },
    ///            "usage": {
    ///              "description": "Usage.",
    ///              "examples": [
    ///                0
    ///              ],
    ///              "type": "number",
    ///              "maximum": 255.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "TLSA"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "TLSA"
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
    pub struct DnsRecordsTlsaRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted TLSA content. See 'data' to set TLSA properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsTlsaRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsTlsaRecordType>,
    }

    impl ::std::default::Default for DnsRecordsTlsaRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsTlsaRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsTlsaRecord {
            Default::default()
        }
    }

    ///Components of a TLSA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a TLSA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "certificate": {
    ///      "description": "Certificate.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "matching_type": {
    ///      "description": "Matching Type.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "selector": {
    ///      "description": "Selector.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "usage": {
    ///      "description": "Usage.",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "number",
    ///      "maximum": 255.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsTlsaRecordData {
        ///Certificate.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matching_type: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsTlsaRecordData {
        fn default() -> Self {
            Self {
                certificate: Default::default(),
                matching_type: Default::default(),
                selector: Default::default(),
                usage: Default::default(),
            }
        }
    }

    impl DnsRecordsTlsaRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsTlsaRecordData {
            Default::default()
        }
    }

    ///Time To Live (TTL) of the DNS record in seconds. Setting to 1 means
    /// 'automatic'. Value must be between 60 and 86400, with the minimum
    /// reduced to 30 for Enterprise zones.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Time To Live (TTL) of the DNS record in seconds.
    /// Setting to 1 means 'automatic'. Value must be between 60 and 86400, with
    /// the minimum reduced to 30 for Enterprise zones.",
    ///  "examples": [
    ///    3600
    ///  ],
    ///  "type": "number",
    ///  "anyOf": [
    ///    {
    ///      "examples": [
    ///        3600
    ///      ],
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 30.0
    ///    },
    ///    {
    ///      "type": "number",
    ///      "enum": [
    ///        1.0
    ///      ]
    ///    }
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsTtl {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<f64>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<DnsRecordsTtlSubtype1>,
    }

    impl ::std::default::Default for DnsRecordsTtl {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl DnsRecordsTtl {
        pub fn builder() -> crate::dns::builder::DnsRecordsTtl {
            Default::default()
        }
    }

    ///`DnsRecordsTtlSubtype1`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "number",
    ///  "enum": [
    ///    1.0
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsTtlSubtype1(f64);

    impl ::std::ops::Deref for DnsRecordsTtlSubtype1 {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsTtlSubtype1> for f64 {
        fn from(value: DnsRecordsTtlSubtype1) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<f64> for DnsRecordsTtlSubtype1 {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: f64) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if ![1.0_f64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsRecordsTtlSubtype1 {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<f64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///`DnsRecordsTxtRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "TXT Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Text content for the record. The content must consist of quoted \"character strings\" (RFC 1035), each with a length of up to 255 bytes. Strings exceeding this allowed maximum length are automatically split.\n\nLearn more at <https://www.cloudflare.com/learning/dns/dns-records/dns-txt-record/>."
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "TXT"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "TXT"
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
    pub struct DnsRecordsTxtRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Text content for the record. The content must consist of quoted
        /// "character strings" (RFC 1035), each with a length of up to 255
        /// bytes. Strings exceeding this allowed maximum length are
        /// automatically split.
        ///
        ///Learn more at <https://www.cloudflare.com/learning/dns/dns-records/dns-txt-record/>.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsTxtRecordType>,
    }

    impl ::std::default::Default for DnsRecordsTxtRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                name: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsTxtRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsTxtRecord {
            Default::default()
        }
    }

    ///`DnsRecordsUriRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "URI Record",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-shared-fields"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "content": {
    ///          "description": "Formatted URI content. See 'data' to set URI
    /// properties."
    ///        },
    ///        "data": {
    ///          "description": "Components of a URI record.",
    ///          "type": "object",
    ///          "properties": {
    ///            "target": {
    ///              "description": "The record content.",
    ///              "examples": [
    ///                "http://example.com/example.html"
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "weight": {
    ///              "description": "The record weight.",
    ///              "examples": [
    ///                20
    ///              ],
    ///              "type": "number",
    ///              "maximum": 65535.0,
    ///              "minimum": 0.0,
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "priority": {
    ///          "$ref": "#/components/schemas/dns-records_priority"
    ///        },
    ///        "type": {
    ///          "description": "Record type.",
    ///          "examples": [
    ///            "URI"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "URI"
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
    pub struct DnsRecordsUriRecord {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<DnsRecordsComment>,
        ///Formatted URI content. See 'data' to set URI properties.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<DnsRecordsUriRecordData>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsRecordsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<DnsRecordsPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<DnsRecordsProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub settings: ::std::option::Option<DnsRecordsSettings>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<DnsRecordsTags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<DnsRecordsTtl>,
        ///Record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsRecordsUriRecordType>,
    }

    impl ::std::default::Default for DnsRecordsUriRecord {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                content: Default::default(),
                data: Default::default(),
                name: Default::default(),
                priority: Default::default(),
                proxied: Default::default(),
                settings: Default::default(),
                tags: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsRecordsUriRecord {
        pub fn builder() -> crate::dns::builder::DnsRecordsUriRecord {
            Default::default()
        }
    }

    ///Components of a URI record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of a URI record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The record content.",
    ///      "examples": [
    ///        "http://example.com/example.html"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "weight": {
    ///      "description": "The record weight.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsUriRecordData {
        ///The record content.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsRecordsUriRecordData {
        fn default() -> Self {
            Self {
                target: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl DnsRecordsUriRecordData {
        pub fn builder() -> crate::dns::builder::DnsRecordsUriRecordData {
            Default::default()
        }
    }

    ///`DnsSettingsAccountSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "zone_defaults"
    ///  ],
    ///  "properties": {
    ///    "zone_defaults": {
    ///      "$ref":
    /// "#/components/schemas/dns-settings_dns-settings-account-response"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsAccountSettings {
        pub zone_defaults: DnsSettingsDnsSettingsAccountResponse,
    }

    impl DnsSettingsAccountSettings {
        pub fn builder() -> crate::dns::builder::DnsSettingsAccountSettings {
            Default::default()
        }
    }

    ///`DnsSettingsApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_api-response-common"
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
    pub struct DnsSettingsApiResponseCollection {
        pub errors: DnsSettingsMessages,
        pub messages: DnsSettingsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsSettingsApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsSettingsApiResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsSettingsApiResponseCollection {
            Default::default()
        }
    }

    ///`DnsSettingsApiResponseCollectionResultInfo`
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
    pub struct DnsSettingsApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsSettingsApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsSettingsApiResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsSettingsApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsSettingsApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/dns-settings_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dns-settings_messages"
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
    pub struct DnsSettingsApiResponseCommon {
        pub errors: DnsSettingsMessages,
        pub messages: DnsSettingsMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsSettingsApiResponseCommon {
        pub fn builder() -> crate::dns::builder::DnsSettingsApiResponseCommon {
            Default::default()
        }
    }

    ///`DnsSettingsApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/dns-settings_messages"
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
    ///          "$ref": "#/components/schemas/dns-settings_messages"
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
    pub struct DnsSettingsApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DnsSettingsApiResponseCommonFailureErrorsItem>,
        pub messages: DnsSettingsMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsSettingsApiResponseCommonFailure {
        pub fn builder() -> crate::dns::builder::DnsSettingsApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DnsSettingsApiResponseCommonFailureErrorsItem`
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
    pub struct DnsSettingsApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsSettingsApiResponseCommonFailureErrorsItemSource>,
    }

    impl DnsSettingsApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dns::builder::DnsSettingsApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DnsSettingsApiResponseCommonFailureErrorsItemSource`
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
    pub struct DnsSettingsApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsSettingsApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsSettingsApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dns::builder::DnsSettingsApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DnsSettingsApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsSettingsApiResponseSingle(pub DnsSettingsApiResponseCommon);

    impl ::std::ops::Deref for DnsSettingsApiResponseSingle {
        type Target = DnsSettingsApiResponseCommon;
        fn deref(&self) -> &DnsSettingsApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsApiResponseSingle> for DnsSettingsApiResponseCommon {
        fn from(value: DnsSettingsApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsSettingsApiResponseCommon> for DnsSettingsApiResponseSingle {
        fn from(value: DnsSettingsApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///When the view was created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When the view was created.",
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
    pub struct DnsSettingsCreatedTime(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for DnsSettingsCreatedTime {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsCreatedTime> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: DnsSettingsCreatedTime) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for DnsSettingsCreatedTime {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsSettingsCreatedTime {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsCreatedTime {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsSettingsCreatedTime {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsSettingsCreatedTime {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsSettingsDnsResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/dns-settings_account_settings"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "result"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsResponseSingle {
        pub errors: DnsSettingsMessages,
        pub messages: DnsSettingsMessages,
        pub result: DnsSettingsAccountSettings,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsSettingsDnsResponseSingle {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsResponseSingle {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsAccountPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-settings-patch"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "nameservers": {
    ///          "description": "Settings determining the nameservers through
    /// which the zone should be available.",
    ///          "type": "object",
    ///          "properties": {
    ///            "type": {
    ///              "description": "Nameserver type",
    ///              "examples": [
    ///                "cloudflare.standard"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "cloudflare.standard",
    ///                "cloudflare.standard.random",
    ///                "custom.account",
    ///                "custom.tenant"
    ///              ],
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
    pub struct DnsSettingsDnsSettingsAccountPatch {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flatten_all_cnames: ::std::option::Option<DnsSettingsFlattenAllCnames>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub foundation_dns: ::std::option::Option<DnsSettingsFoundationDns>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub internal_dns: ::std::option::Option<DnsSettingsInternalDnsBase>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub multi_provider: ::std::option::Option<DnsSettingsMultiProvider>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub nameservers: ::std::option::Option<DnsSettingsDnsSettingsAccountPatchNameservers>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_ttl: ::std::option::Option<DnsSettingsNsTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secondary_overrides: ::std::option::Option<DnsSettingsSecondaryOverrides>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub soa: ::std::option::Option<DnsSettingsSoaBase>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zone_mode: ::std::option::Option<DnsSettingsZoneMode>,
    }

    impl ::std::default::Default for DnsSettingsDnsSettingsAccountPatch {
        fn default() -> Self {
            Self {
                flatten_all_cnames: Default::default(),
                foundation_dns: Default::default(),
                internal_dns: Default::default(),
                multi_provider: Default::default(),
                nameservers: Default::default(),
                ns_ttl: Default::default(),
                secondary_overrides: Default::default(),
                soa: Default::default(),
                zone_mode: Default::default(),
            }
        }
    }

    impl DnsSettingsDnsSettingsAccountPatch {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsAccountPatch {
            Default::default()
        }
    }

    ///Settings determining the nameservers through which the zone should be
    /// available.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Settings determining the nameservers through which the
    /// zone should be available.",
    ///  "type": "object",
    ///  "properties": {
    ///    "type": {
    ///      "description": "Nameserver type",
    ///      "examples": [
    ///        "cloudflare.standard"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "cloudflare.standard",
    ///        "cloudflare.standard.random",
    ///        "custom.account",
    ///        "custom.tenant"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsAccountPatchNameservers {
        ///Nameserver type
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsSettingsDnsSettingsAccountPatchNameserversType>,
    }

    impl ::std::default::Default for DnsSettingsDnsSettingsAccountPatchNameservers {
        fn default() -> Self {
            Self {
                type_: Default::default(),
            }
        }
    }

    impl DnsSettingsDnsSettingsAccountPatchNameservers {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsAccountPatchNameservers {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsAccountResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-settings-response"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "nameservers"
    ///      ],
    ///      "properties": {
    ///        "nameservers": {
    ///          "description": "Settings determining the nameservers through
    /// which the zone should be available.",
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "description": "Nameserver type",
    ///              "examples": [
    ///                "cloudflare.standard"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "cloudflare.standard",
    ///                "cloudflare.standard.random",
    ///                "custom.account",
    ///                "custom.tenant"
    ///              ],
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
    pub struct DnsSettingsDnsSettingsAccountResponse {
        pub flatten_all_cnames: DnsSettingsFlattenAllCnames,
        pub foundation_dns: DnsSettingsFoundationDns,
        pub internal_dns: DnsSettingsDnsSettingsAccountResponseInternalDns,
        pub multi_provider: DnsSettingsMultiProvider,
        pub nameservers: DnsSettingsDnsSettingsAccountResponseNameservers,
        pub ns_ttl: DnsSettingsNsTtl,
        pub secondary_overrides: DnsSettingsSecondaryOverrides,
        pub soa: DnsSettingsDnsSettingsAccountResponseSoa,
        pub zone_mode: DnsSettingsZoneMode,
    }

    impl DnsSettingsDnsSettingsAccountResponse {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsAccountResponse {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsAccountResponseInternalDns`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "reference_zone_id"
    ///  ],
    ///  "properties": {
    ///    "reference_zone_id": {
    ///      "description": "The ID of the zone to fallback to.",
    ///      "examples": [
    ///        {
    ///          "description": "Identifier.",
    ///          "example": "023e105f4ecef8ad9ca31a8372d0c353",
    ///          "maxLength": 32,
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsAccountResponseInternalDns {
        ///The ID of the zone to fallback to.
        pub reference_zone_id: ::std::string::String,
    }

    impl DnsSettingsDnsSettingsAccountResponseInternalDns {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsAccountResponseInternalDns {
            Default::default()
        }
    }

    ///Settings determining the nameservers through which the zone should be
    /// available.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Settings determining the nameservers through which the
    /// zone should be available.",
    ///  "type": "object",
    ///  "required": [
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "type": {
    ///      "description": "Nameserver type",
    ///      "examples": [
    ///        "cloudflare.standard"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "cloudflare.standard",
    ///        "cloudflare.standard.random",
    ///        "custom.account",
    ///        "custom.tenant"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsAccountResponseNameservers {
        ///Nameserver type
        #[serde(rename = "type")]
        pub type_: DnsSettingsDnsSettingsAccountResponseNameserversType,
    }

    impl DnsSettingsDnsSettingsAccountResponseNameservers {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsAccountResponseNameservers {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsAccountResponseSoa`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "expire",
    ///    "min_ttl",
    ///    "mname",
    ///    "refresh",
    ///    "retry",
    ///    "rname",
    ///    "ttl"
    ///  ],
    ///  "properties": {
    ///    "expire": {
    ///      "type": "number",
    ///      "maximum": 2419200.0,
    ///      "minimum": 86400.0
    ///    },
    ///    "min_ttl": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 60.0
    ///    },
    ///    "mname": {
    ///      "type": [
    ///        "null",
    ///        "string"
    ///      ]
    ///    },
    ///    "refresh": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0
    ///    },
    ///    "retry": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0
    ///    },
    ///    "rname": {
    ///      "type": "string"
    ///    },
    ///    "ttl": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 300.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsAccountResponseSoa {
        pub expire: f64,
        pub min_ttl: f64,
        pub mname: ::std::option::Option<::std::string::String>,
        pub refresh: f64,
        pub retry: f64,
        pub rname: ::std::string::String,
        pub ttl: f64,
    }

    impl DnsSettingsDnsSettingsAccountResponseSoa {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsAccountResponseSoa {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsBase`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "flatten_all_cnames": {
    ///      "$ref": "#/components/schemas/dns-settings_flatten_all_cnames"
    ///    },
    ///    "foundation_dns": {
    ///      "$ref": "#/components/schemas/dns-settings_foundation_dns"
    ///    },
    ///    "internal_dns": {
    ///      "$ref": "#/components/schemas/dns-settings_internal_dns_base"
    ///    },
    ///    "multi_provider": {
    ///      "$ref": "#/components/schemas/dns-settings_multi_provider"
    ///    },
    ///    "ns_ttl": {
    ///      "$ref": "#/components/schemas/dns-settings_ns_ttl"
    ///    },
    ///    "secondary_overrides": {
    ///      "$ref": "#/components/schemas/dns-settings_secondary_overrides"
    ///    },
    ///    "soa": {
    ///      "$ref": "#/components/schemas/dns-settings_soa-base"
    ///    },
    ///    "zone_mode": {
    ///      "$ref": "#/components/schemas/dns-settings_zone_mode"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsBase {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flatten_all_cnames: ::std::option::Option<DnsSettingsFlattenAllCnames>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub foundation_dns: ::std::option::Option<DnsSettingsFoundationDns>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub internal_dns: ::std::option::Option<DnsSettingsInternalDnsBase>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub multi_provider: ::std::option::Option<DnsSettingsMultiProvider>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_ttl: ::std::option::Option<DnsSettingsNsTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secondary_overrides: ::std::option::Option<DnsSettingsSecondaryOverrides>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub soa: ::std::option::Option<DnsSettingsSoaBase>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zone_mode: ::std::option::Option<DnsSettingsZoneMode>,
    }

    impl ::std::default::Default for DnsSettingsDnsSettingsBase {
        fn default() -> Self {
            Self {
                flatten_all_cnames: Default::default(),
                foundation_dns: Default::default(),
                internal_dns: Default::default(),
                multi_provider: Default::default(),
                ns_ttl: Default::default(),
                secondary_overrides: Default::default(),
                soa: Default::default(),
                zone_mode: Default::default(),
            }
        }
    }

    impl DnsSettingsDnsSettingsBase {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsBase {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-settings-base"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsSettingsDnsSettingsPatch(pub DnsSettingsDnsSettingsBase);

    impl ::std::ops::Deref for DnsSettingsDnsSettingsPatch {
        type Target = DnsSettingsDnsSettingsBase;
        fn deref(&self) -> &DnsSettingsDnsSettingsBase {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsDnsSettingsPatch> for DnsSettingsDnsSettingsBase {
        fn from(value: DnsSettingsDnsSettingsPatch) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsSettingsDnsSettingsBase> for DnsSettingsDnsSettingsPatch {
        fn from(value: DnsSettingsDnsSettingsBase) -> Self {
            Self(value)
        }
    }

    ///`DnsSettingsDnsSettingsResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-settings-base"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "flatten_all_cnames",
    ///        "foundation_dns",
    ///        "internal_dns",
    ///        "multi_provider",
    ///        "ns_ttl",
    ///        "secondary_overrides",
    ///        "soa",
    ///        "zone_mode"
    ///      ],
    ///      "properties": {
    ///        "internal_dns": {
    ///          "$ref":
    /// "#/components/schemas/dns-settings_internal_dns_response"
    ///        },
    ///        "soa": {
    ///          "$ref": "#/components/schemas/dns-settings_soa-response"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsResponse {
        pub flatten_all_cnames: DnsSettingsFlattenAllCnames,
        pub foundation_dns: DnsSettingsFoundationDns,
        pub internal_dns: DnsSettingsDnsSettingsResponseInternalDns,
        pub multi_provider: DnsSettingsMultiProvider,
        pub ns_ttl: DnsSettingsNsTtl,
        pub secondary_overrides: DnsSettingsSecondaryOverrides,
        pub soa: DnsSettingsDnsSettingsResponseSoa,
        pub zone_mode: DnsSettingsZoneMode,
    }

    impl DnsSettingsDnsSettingsResponse {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsResponse {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsResponseInternalDns`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "reference_zone_id"
    ///  ],
    ///  "properties": {
    ///    "reference_zone_id": {
    ///      "description": "The ID of the zone to fallback to.",
    ///      "examples": [
    ///        {
    ///          "description": "Identifier.",
    ///          "example": "023e105f4ecef8ad9ca31a8372d0c353",
    ///          "maxLength": 32,
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsResponseInternalDns {
        ///The ID of the zone to fallback to.
        pub reference_zone_id: ::std::string::String,
    }

    impl DnsSettingsDnsSettingsResponseInternalDns {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsResponseInternalDns {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsResponseSoa`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "expire",
    ///    "min_ttl",
    ///    "mname",
    ///    "refresh",
    ///    "retry",
    ///    "rname",
    ///    "ttl"
    ///  ],
    ///  "properties": {
    ///    "expire": {
    ///      "type": "number",
    ///      "maximum": 2419200.0,
    ///      "minimum": 86400.0
    ///    },
    ///    "min_ttl": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 60.0
    ///    },
    ///    "mname": {
    ///      "type": [
    ///        "null",
    ///        "string"
    ///      ]
    ///    },
    ///    "refresh": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0
    ///    },
    ///    "retry": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0
    ///    },
    ///    "rname": {
    ///      "type": "string"
    ///    },
    ///    "ttl": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 300.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsResponseSoa {
        pub expire: f64,
        pub min_ttl: f64,
        pub mname: ::std::option::Option<::std::string::String>,
        pub refresh: f64,
        pub retry: f64,
        pub rname: ::std::string::String,
        pub ttl: f64,
    }

    impl DnsSettingsDnsSettingsResponseSoa {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsResponseSoa {
            Default::default()
        }
    }

    ///Settings determining the nameservers through which the zone should be
    /// available.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Settings determining the nameservers through which the
    /// zone should be available.",
    ///  "type": "object",
    ///  "properties": {
    ///    "ns_set": {
    ///      "description": "Configured nameserver set to be used for this
    /// zone",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "maximum": 5.0,
    ///      "minimum": 1.0,
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "Nameserver type",
    ///      "examples": [
    ///        "cloudflare.standard"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "cloudflare.standard",
    ///        "custom.account",
    ///        "custom.tenant",
    ///        "custom.zone"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsZonePatchNameservers {
        ///Configured nameserver set to be used for this zone
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_set: ::std::option::Option<::std::num::NonZeroU64>,
        ///Nameserver type
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<DnsSettingsDnsSettingsZonePatchNameserversType>,
    }

    impl ::std::default::Default for DnsSettingsDnsSettingsZonePatchNameservers {
        fn default() -> Self {
            Self {
                ns_set: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl DnsSettingsDnsSettingsZonePatchNameservers {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsZonePatchNameservers {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsZoneResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-settings-response"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "nameservers"
    ///      ],
    ///      "properties": {
    ///        "nameservers": {
    ///          "description": "Settings determining the nameservers through
    /// which the zone should be available.",
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "ns_set": {
    ///              "description": "Configured nameserver set to be used for
    /// this zone",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "integer",
    ///              "maximum": 5.0,
    ///              "minimum": 1.0,
    ///              "x-auditable": true
    ///            },
    ///            "type": {
    ///              "description": "Nameserver type",
    ///              "examples": [
    ///                "cloudflare.standard"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "cloudflare.standard",
    ///                "custom.account",
    ///                "custom.tenant",
    ///                "custom.zone"
    ///              ],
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
    pub struct DnsSettingsDnsSettingsZoneResponse {
        pub flatten_all_cnames: DnsSettingsFlattenAllCnames,
        pub foundation_dns: DnsSettingsFoundationDns,
        pub internal_dns: DnsSettingsDnsSettingsZoneResponseInternalDns,
        pub multi_provider: DnsSettingsMultiProvider,
        pub nameservers: DnsSettingsDnsSettingsZoneResponseNameservers,
        pub ns_ttl: DnsSettingsNsTtl,
        pub secondary_overrides: DnsSettingsSecondaryOverrides,
        pub soa: DnsSettingsDnsSettingsZoneResponseSoa,
        pub zone_mode: DnsSettingsZoneMode,
    }

    impl DnsSettingsDnsSettingsZoneResponse {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsZoneResponse {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsZoneResponseInternalDns`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "reference_zone_id"
    ///  ],
    ///  "properties": {
    ///    "reference_zone_id": {
    ///      "description": "The ID of the zone to fallback to.",
    ///      "examples": [
    ///        {
    ///          "description": "Identifier.",
    ///          "example": "023e105f4ecef8ad9ca31a8372d0c353",
    ///          "maxLength": 32,
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsZoneResponseInternalDns {
        ///The ID of the zone to fallback to.
        pub reference_zone_id: ::std::string::String,
    }

    impl DnsSettingsDnsSettingsZoneResponseInternalDns {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsZoneResponseInternalDns {
            Default::default()
        }
    }

    ///Settings determining the nameservers through which the zone should be
    /// available.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Settings determining the nameservers through which the
    /// zone should be available.",
    ///  "type": "object",
    ///  "required": [
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "ns_set": {
    ///      "description": "Configured nameserver set to be used for this
    /// zone",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "maximum": 5.0,
    ///      "minimum": 1.0,
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "Nameserver type",
    ///      "examples": [
    ///        "cloudflare.standard"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "cloudflare.standard",
    ///        "custom.account",
    ///        "custom.tenant",
    ///        "custom.zone"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsZoneResponseNameservers {
        ///Configured nameserver set to be used for this zone
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_set: ::std::option::Option<::std::num::NonZeroU64>,
        ///Nameserver type
        #[serde(rename = "type")]
        pub type_: DnsSettingsDnsSettingsZoneResponseNameserversType,
    }

    impl DnsSettingsDnsSettingsZoneResponseNameservers {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsZoneResponseNameservers {
            Default::default()
        }
    }

    ///`DnsSettingsDnsSettingsZoneResponseSoa`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "expire",
    ///    "min_ttl",
    ///    "mname",
    ///    "refresh",
    ///    "retry",
    ///    "rname",
    ///    "ttl"
    ///  ],
    ///  "properties": {
    ///    "expire": {
    ///      "type": "number",
    ///      "maximum": 2419200.0,
    ///      "minimum": 86400.0
    ///    },
    ///    "min_ttl": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 60.0
    ///    },
    ///    "mname": {
    ///      "type": [
    ///        "null",
    ///        "string"
    ///      ]
    ///    },
    ///    "refresh": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0
    ///    },
    ///    "retry": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0
    ///    },
    ///    "rname": {
    ///      "type": "string"
    ///    },
    ///    "ttl": {
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 300.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsZoneResponseSoa {
        pub expire: f64,
        pub min_ttl: f64,
        pub mname: ::std::option::Option<::std::string::String>,
        pub refresh: f64,
        pub retry: f64,
        pub rname: ::std::string::String,
        pub ttl: f64,
    }

    impl DnsSettingsDnsSettingsZoneResponseSoa {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsZoneResponseSoa {
            Default::default()
        }
    }

    ///`DnsSettingsDnsView`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created_time": {
    ///      "$ref": "#/components/schemas/dns-settings_created_time"
    ///    },
    ///    "modified_time": {
    ///      "$ref": "#/components/schemas/dns-settings_modified_time"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/dns-settings_name"
    ///    },
    ///    "zones": {
    ///      "$ref": "#/components/schemas/dns-settings_zones"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsView {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_time: ::std::option::Option<DnsSettingsCreatedTime>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_time: ::std::option::Option<DnsSettingsModifiedTime>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DnsSettingsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zones: ::std::option::Option<DnsSettingsZones>,
    }

    impl ::std::default::Default for DnsSettingsDnsView {
        fn default() -> Self {
            Self {
                created_time: Default::default(),
                modified_time: Default::default(),
                name: Default::default(),
                zones: Default::default(),
            }
        }
    }

    impl DnsSettingsDnsView {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsView {
            Default::default()
        }
    }

    ///`DnsSettingsDnsViewPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-view"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsSettingsDnsViewPatch(pub DnsSettingsDnsView);

    impl ::std::ops::Deref for DnsSettingsDnsViewPatch {
        type Target = DnsSettingsDnsView;
        fn deref(&self) -> &DnsSettingsDnsView {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsDnsViewPatch> for DnsSettingsDnsView {
        fn from(value: DnsSettingsDnsViewPatch) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsSettingsDnsView> for DnsSettingsDnsViewPatch {
        fn from(value: DnsSettingsDnsView) -> Self {
            Self(value)
        }
    }

    ///`DnsSettingsDnsViewPost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-view"
    ///    }
    ///  ],
    ///  "required": [
    ///    "name",
    ///    "zones"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsViewPost {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_time: ::std::option::Option<DnsSettingsCreatedTime>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_time: ::std::option::Option<DnsSettingsModifiedTime>,
        pub name: DnsSettingsName,
        pub zones: DnsSettingsZones,
    }

    impl DnsSettingsDnsViewPost {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsViewPost {
            Default::default()
        }
    }

    ///`DnsSettingsDnsViewResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-view"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "$ref": "#/components/schemas/dns-settings_identifier"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "created_time",
    ///    "id",
    ///    "modified_time",
    ///    "name",
    ///    "zones"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsViewResponse {
        pub created_time: DnsSettingsCreatedTime,
        pub id: DnsSettingsIdentifier,
        pub modified_time: DnsSettingsModifiedTime,
        pub name: DnsSettingsName,
        pub zones: DnsSettingsZones,
    }

    impl DnsSettingsDnsViewResponse {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsViewResponse {
            Default::default()
        }
    }

    ///`DnsSettingsDnsViewResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/dns-settings_dns-view-response"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsViewResponseCollection {
        pub errors: DnsSettingsMessages,
        pub messages: DnsSettingsMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<DnsSettingsDnsViewResponse>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DnsSettingsDnsViewResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsSettingsDnsViewResponseCollection {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsViewResponseCollection {
            Default::default()
        }
    }

    ///`DnsSettingsDnsViewResponseCollectionResultInfo`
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
    pub struct DnsSettingsDnsViewResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsSettingsDnsViewResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DnsSettingsDnsViewResponseCollectionResultInfo {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsViewResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DnsSettingsDnsViewResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/dns-settings_dns-view-response"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsViewResponseSingle {
        pub errors: DnsSettingsMessages,
        pub messages: DnsSettingsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnsSettingsDnsViewResponse>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsSettingsDnsViewResponseSingle {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsViewResponseSingle {
            Default::default()
        }
    }

    ///Whether to flatten all CNAME records in the zone. Note that, due to DNS
    /// limitations, a CNAME record at the zone apex will always be flattened.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to flatten all CNAME records in the zone. Note
    /// that, due to DNS limitations, a CNAME record at the zone apex will
    /// always be flattened.",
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
    pub struct DnsSettingsFlattenAllCnames(pub bool);

    impl ::std::ops::Deref for DnsSettingsFlattenAllCnames {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsFlattenAllCnames> for bool {
        fn from(value: DnsSettingsFlattenAllCnames) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnsSettingsFlattenAllCnames {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsSettingsFlattenAllCnames {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsFlattenAllCnames {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsSettingsFlattenAllCnames {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsSettingsFlattenAllCnames {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether to enable Foundation DNS Advanced Nameservers on the zone.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to enable Foundation DNS Advanced Nameservers
    /// on the zone.",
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
    pub struct DnsSettingsFoundationDns(pub bool);

    impl ::std::ops::Deref for DnsSettingsFoundationDns {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsFoundationDns> for bool {
        fn from(value: DnsSettingsFoundationDns) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnsSettingsFoundationDns {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsSettingsFoundationDns {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsFoundationDns {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsSettingsFoundationDns {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsSettingsFoundationDns {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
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
    pub struct DnsSettingsIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsSettingsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsIdentifier> for ::std::string::String {
        fn from(value: DnsSettingsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsSettingsIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsSettingsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsSettingsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsSettingsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Settings for this internal zone.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Settings for this internal zone.",
    ///  "type": "object",
    ///  "properties": {
    ///    "reference_zone_id": {
    ///      "description": "The ID of the zone to fallback to.",
    ///      "examples": [
    ///        {
    ///          "description": "Identifier.",
    ///          "example": "023e105f4ecef8ad9ca31a8372d0c353",
    ///          "maxLength": 32,
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsInternalDnsBase {
        ///The ID of the zone to fallback to.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_zone_id: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsSettingsInternalDnsBase {
        fn default() -> Self {
            Self {
                reference_zone_id: Default::default(),
            }
        }
    }

    impl DnsSettingsInternalDnsBase {
        pub fn builder() -> crate::dns::builder::DnsSettingsInternalDnsBase {
            Default::default()
        }
    }

    ///`DnsSettingsInternalDnsResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_internal_dns_base"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "reference_zone_id"
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsInternalDnsResponse {
        ///The ID of the zone to fallback to.
        pub reference_zone_id: ::std::string::String,
    }

    impl DnsSettingsInternalDnsResponse {
        pub fn builder() -> crate::dns::builder::DnsSettingsInternalDnsResponse {
            Default::default()
        }
    }

    ///`DnsSettingsMessages`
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
    pub struct DnsSettingsMessages(pub ::std::vec::Vec<DnsSettingsMessagesItem>);

    impl ::std::ops::Deref for DnsSettingsMessages {
        type Target = ::std::vec::Vec<DnsSettingsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsSettingsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsMessages> for ::std::vec::Vec<DnsSettingsMessagesItem> {
        fn from(value: DnsSettingsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsSettingsMessagesItem>> for DnsSettingsMessages {
        fn from(value: ::std::vec::Vec<DnsSettingsMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DnsSettingsMessagesItem`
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
    pub struct DnsSettingsMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnsSettingsMessagesItemSource>,
    }

    impl DnsSettingsMessagesItem {
        pub fn builder() -> crate::dns::builder::DnsSettingsMessagesItem {
            Default::default()
        }
    }

    ///`DnsSettingsMessagesItemSource`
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
    pub struct DnsSettingsMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnsSettingsMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnsSettingsMessagesItemSource {
        pub fn builder() -> crate::dns::builder::DnsSettingsMessagesItemSource {
            Default::default()
        }
    }

    ///When the view was last modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When the view was last modified.",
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
    pub struct DnsSettingsModifiedTime(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for DnsSettingsModifiedTime {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsModifiedTime> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: DnsSettingsModifiedTime) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for DnsSettingsModifiedTime {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsSettingsModifiedTime {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsModifiedTime {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsSettingsModifiedTime {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsSettingsModifiedTime {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether to enable multi-provider DNS, which causes Cloudflare to
    /// activate the zone even when non-Cloudflare NS records exist, and to
    /// respect NS records at the zone apex during outbound zone transfers.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to enable multi-provider DNS, which causes
    /// Cloudflare to activate the zone even when non-Cloudflare NS records
    /// exist, and to respect NS records at the zone apex during outbound zone
    /// transfers.",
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
    pub struct DnsSettingsMultiProvider(pub bool);

    impl ::std::ops::Deref for DnsSettingsMultiProvider {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsMultiProvider> for bool {
        fn from(value: DnsSettingsMultiProvider) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnsSettingsMultiProvider {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsSettingsMultiProvider {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsMultiProvider {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsSettingsMultiProvider {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsSettingsMultiProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The name of the view.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The name of the view.",
    ///  "examples": [
    ///    "my view"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 255,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct DnsSettingsName(::std::string::String);

    impl ::std::ops::Deref for DnsSettingsName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsName> for ::std::string::String {
        fn from(value: DnsSettingsName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsSettingsName {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 255usize {
                return Err("longer than 255 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsSettingsName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsSettingsName {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsSettingsName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DnsSettingsNsTtl`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The time to live (TTL) of the zone's nameserver (NS)
    /// records.",
    ///  "examples": [
    ///    86400
    ///  ],
    ///  "type": "number",
    ///  "maximum": 86400.0,
    ///  "minimum": 30.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsSettingsNsTtl(pub f64);

    impl ::std::ops::Deref for DnsSettingsNsTtl {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsNsTtl> for f64 {
        fn from(value: DnsSettingsNsTtl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsSettingsNsTtl {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsSettingsNsTtl {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsNsTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsSettingsNsTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsSettingsNsTtl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsSettingsSchemasDnsResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/dns-settings_dns-settings-zone-response"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "result"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsSchemasDnsResponseSingle {
        pub errors: DnsSettingsMessages,
        pub messages: DnsSettingsMessages,
        pub result: DnsSettingsDnsSettingsZoneResponse,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnsSettingsSchemasDnsResponseSingle {
        pub fn builder() -> crate::dns::builder::DnsSettingsSchemasDnsResponseSingle {
            Default::default()
        }
    }

    ///Allows a Secondary DNS zone to use (proxied) override records and CNAME
    /// flattening at the zone apex.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Allows a Secondary DNS zone to use (proxied) override
    /// records and CNAME flattening at the zone apex.",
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
    pub struct DnsSettingsSecondaryOverrides(pub bool);

    impl ::std::ops::Deref for DnsSettingsSecondaryOverrides {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsSecondaryOverrides> for bool {
        fn from(value: DnsSettingsSecondaryOverrides) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnsSettingsSecondaryOverrides {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsSettingsSecondaryOverrides {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsSecondaryOverrides {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsSettingsSecondaryOverrides {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsSettingsSecondaryOverrides {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Components of the zone's SOA record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Components of the zone's SOA record.",
    ///  "type": "object",
    ///  "properties": {
    ///    "expire": {
    ///      "description": "Time in seconds of being unable to query the
    /// primary server after which secondary servers should stop serving the
    /// zone.",
    ///      "examples": [
    ///        604800
    ///      ],
    ///      "type": "number",
    ///      "maximum": 2419200.0,
    ///      "minimum": 86400.0,
    ///      "x-auditable": true
    ///    },
    ///    "min_ttl": {
    ///      "description": "The time to live (TTL) for negative caching of
    /// records within the zone.",
    ///      "examples": [
    ///        1800
    ///      ],
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 60.0,
    ///      "x-auditable": true
    ///    },
    ///    "mname": {
    ///      "description": "The primary nameserver, which may be used for
    /// outbound zone transfers. If null, a Cloudflare-assigned value will be
    /// used.",
    ///      "examples": [
    ///        "kristina.ns.cloudflare.com"
    ///      ],
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "refresh": {
    ///      "description": "Time in seconds after which secondary servers should re-check the SOA record to see if the zone has been updated.",
    ///      "examples": [
    ///        10000
    ///      ],
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0,
    ///      "x-auditable": true
    ///    },
    ///    "retry": {
    ///      "description": "Time in seconds after which secondary servers
    /// should retry queries after the primary server was unresponsive.",
    ///      "examples": [
    ///        2400
    ///      ],
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 600.0,
    ///      "x-auditable": true
    ///    },
    ///    "rname": {
    ///      "description": "The email address of the zone administrator, with
    /// the first label representing the local part of the email address.",
    ///      "examples": [
    ///        "admin.example.com"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "ttl": {
    ///      "description": "The time to live (TTL) of the SOA record itself.",
    ///      "examples": [
    ///        3600
    ///      ],
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 300.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsSoaBase {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expire: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub min_ttl: ::std::option::Option<f64>,
        ///The primary nameserver, which may be used for outbound zone
        /// transfers. If null, a Cloudflare-assigned value will be used.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mname: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub refresh: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retry: ::std::option::Option<f64>,
        ///The email address of the zone administrator, with the first label
        /// representing the local part of the email address.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rname: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DnsSettingsSoaBase {
        fn default() -> Self {
            Self {
                expire: Default::default(),
                min_ttl: Default::default(),
                mname: Default::default(),
                refresh: Default::default(),
                retry: Default::default(),
                rname: Default::default(),
                ttl: Default::default(),
            }
        }
    }

    impl DnsSettingsSoaBase {
        pub fn builder() -> crate::dns::builder::DnsSettingsSoaBase {
            Default::default()
        }
    }

    ///`DnsSettingsSoaResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_soa-base"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "expire",
    ///        "min_ttl",
    ///        "mname",
    ///        "refresh",
    ///        "retry",
    ///        "rname",
    ///        "ttl"
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsSoaResponse {
        pub expire: f64,
        pub min_ttl: f64,
        ///The primary nameserver, which may be used for outbound zone
        /// transfers. If null, a Cloudflare-assigned value will be used.
        pub mname: ::std::option::Option<::std::string::String>,
        pub refresh: f64,
        pub retry: f64,
        ///The email address of the zone administrator, with the first label
        /// representing the local part of the email address.
        pub rname: ::std::string::String,
        pub ttl: f64,
    }

    impl DnsSettingsSoaResponse {
        pub fn builder() -> crate::dns::builder::DnsSettingsSoaResponse {
            Default::default()
        }
    }

    ///The list of zones linked to this view.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The list of zones linked to this view.",
    ///  "type": "array",
    ///  "items": {
    ///    "description": "The zone ID.",
    ///    "examples": [
    ///      "372e67954025e0ba6aaa6d586b9e0b59"
    ///    ],
    ///    "type": "string",
    ///    "maxLength": 32,
    ///    "minLength": 32,
    ///    "x-auditable": true
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsSettingsZones(pub ::std::vec::Vec<DnsSettingsZonesItem>);

    impl ::std::ops::Deref for DnsSettingsZones {
        type Target = ::std::vec::Vec<DnsSettingsZonesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnsSettingsZonesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsZones> for ::std::vec::Vec<DnsSettingsZonesItem> {
        fn from(value: DnsSettingsZones) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnsSettingsZonesItem>> for DnsSettingsZones {
        fn from(value: ::std::vec::Vec<DnsSettingsZonesItem>) -> Self {
            Self(value)
        }
    }

    ///The zone ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The zone ID.",
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b59"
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
    pub struct DnsSettingsZonesItem(::std::string::String);

    impl ::std::ops::Deref for DnsSettingsZonesItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsZonesItem> for ::std::string::String {
        fn from(value: DnsSettingsZonesItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsSettingsZonesItem {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsZonesItem {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsSettingsZonesItem {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsSettingsZonesItem {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsSettingsZonesItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Algorithm key code.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Algorithm key code.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "13"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecAlgorithm(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecAlgorithm {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecAlgorithm> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecAlgorithm) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecAlgorithm {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnssecApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/dnssec_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dnssec_messages"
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
    pub struct DnssecApiResponseCommon {
        pub errors: DnssecMessages,
        pub messages: DnssecMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecApiResponseCommon {
        pub fn builder() -> crate::dns::builder::DnssecApiResponseCommon {
            Default::default()
        }
    }

    ///`DnssecApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/dnssec_messages"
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
    ///          "$ref": "#/components/schemas/dnssec_messages"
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
    pub struct DnssecApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DnssecApiResponseCommonFailureErrorsItem>,
        pub messages: DnssecMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecApiResponseCommonFailure {
        pub fn builder() -> crate::dns::builder::DnssecApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DnssecApiResponseCommonFailureErrorsItem`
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
    pub struct DnssecApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnssecApiResponseCommonFailureErrorsItemSource>,
    }

    impl DnssecApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dns::builder::DnssecApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DnssecApiResponseCommonFailureErrorsItemSource`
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
    pub struct DnssecApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnssecApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnssecApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dns::builder::DnssecApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DnssecApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dnssec_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecApiResponseSingle(pub DnssecApiResponseCommon);

    impl ::std::ops::Deref for DnssecApiResponseSingle {
        type Target = DnssecApiResponseCommon;
        fn deref(&self) -> &DnssecApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecApiResponseSingle> for DnssecApiResponseCommon {
        fn from(value: DnssecApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnssecApiResponseCommon> for DnssecApiResponseSingle {
        fn from(value: DnssecApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`DnssecDeleteDnssecResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dnssec_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "examples": [
    ///            ""
    ///          ],
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecDeleteDnssecResponseSingle {
        pub errors: DnssecMessages,
        pub messages: DnssecMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<::std::string::String>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecDeleteDnssecResponseSingle {
        pub fn builder() -> crate::dns::builder::DnssecDeleteDnssecResponseSingle {
            Default::default()
        }
    }

    ///Digest hash.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Digest hash.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "48E939042E82C22542CB377B580DFDC52A361CEFDC72E7F9107E2B6BD9306A45"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDigest(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDigest {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDigest> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDigest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDigest {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///Type of digest algorithm.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Type of digest algorithm.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "SHA256"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDigestAlgorithm(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDigestAlgorithm {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDigestAlgorithm> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDigestAlgorithm) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDigestAlgorithm {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///Coded type for digest algorithm.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Coded type for digest algorithm.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDigestType(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDigestType {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDigestType> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDigestType) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDigestType {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnssecDnssec`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "$ref": "#/components/schemas/dnssec_algorithm"
    ///    },
    ///    "digest": {
    ///      "$ref": "#/components/schemas/dnssec_digest"
    ///    },
    ///    "digest_algorithm": {
    ///      "$ref": "#/components/schemas/dnssec_digest_algorithm"
    ///    },
    ///    "digest_type": {
    ///      "$ref": "#/components/schemas/dnssec_digest_type"
    ///    },
    ///    "dnssec_multi_signer": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_multi_signer"
    ///    },
    ///    "dnssec_presigned": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_presigned"
    ///    },
    ///    "dnssec_use_nsec3": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_use_nsec3"
    ///    },
    ///    "ds": {
    ///      "$ref": "#/components/schemas/dnssec_ds"
    ///    },
    ///    "flags": {
    ///      "$ref": "#/components/schemas/dnssec_flags"
    ///    },
    ///    "key_tag": {
    ///      "$ref": "#/components/schemas/dnssec_key_tag"
    ///    },
    ///    "key_type": {
    ///      "$ref": "#/components/schemas/dnssec_key_type"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/dnssec_modified_on"
    ///    },
    ///    "public_key": {
    ///      "$ref": "#/components/schemas/dnssec_public_key"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/dnssec_status"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecDnssec {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<DnssecAlgorithm>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest: ::std::option::Option<DnssecDigest>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_algorithm: ::std::option::Option<DnssecDigestAlgorithm>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_type: ::std::option::Option<DnssecDigestType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_multi_signer: ::std::option::Option<DnssecDnssecMultiSigner>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_presigned: ::std::option::Option<DnssecDnssecPresigned>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_use_nsec3: ::std::option::Option<DnssecDnssecUseNsec3>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ds: ::std::option::Option<DnssecDs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<DnssecFlags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<DnssecKeyTag>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_type: ::std::option::Option<DnssecKeyType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<DnssecModifiedOn>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<DnssecPublicKey>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<DnssecStatus>,
    }

    impl ::std::default::Default for DnssecDnssec {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                digest: Default::default(),
                digest_algorithm: Default::default(),
                digest_type: Default::default(),
                dnssec_multi_signer: Default::default(),
                dnssec_presigned: Default::default(),
                dnssec_use_nsec3: Default::default(),
                ds: Default::default(),
                flags: Default::default(),
                key_tag: Default::default(),
                key_type: Default::default(),
                modified_on: Default::default(),
                public_key: Default::default(),
                status: Default::default(),
            }
        }
    }

    impl DnssecDnssec {
        pub fn builder() -> crate::dns::builder::DnssecDnssec {
            Default::default()
        }
    }

    ///If true, multi-signer DNSSEC is enabled on the zone, allowing multiple
    ///providers to serve a DNSSEC-signed zone at the same time.
    ///This is required for DNSKEY records (except those automatically
    ///generated by Cloudflare) to be added to the zone.
    ///
    ///See [Multi-signer DNSSEC](https://developers.cloudflare.com/dns/dnssec/multi-signer-dnssec/) for details.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If true, multi-signer DNSSEC is enabled on the zone, allowing multiple\nproviders to serve a DNSSEC-signed zone at the same time.\nThis is required for DNSKEY records (except those automatically\ngenerated by Cloudflare) to be added to the zone.\n\nSee [Multi-signer DNSSEC](https://developers.cloudflare.com/dns/dnssec/multi-signer-dnssec/) for details.",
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
    pub struct DnssecDnssecMultiSigner(pub bool);

    impl ::std::ops::Deref for DnssecDnssecMultiSigner {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDnssecMultiSigner> for bool {
        fn from(value: DnssecDnssecMultiSigner) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnssecDnssecMultiSigner {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnssecDnssecMultiSigner {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecDnssecMultiSigner {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnssecDnssecMultiSigner {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnssecDnssecMultiSigner {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If true, allows Cloudflare to transfer in a DNSSEC-signed zone
    ///including signatures from an external provider, without requiring
    ///Cloudflare to sign any records on the fly.
    ///
    ///Note that this feature has some limitations.
    ///See [Cloudflare as Secondary](https://developers.cloudflare.com/dns/zone-setups/zone-transfers/cloudflare-as-secondary/setup/#dnssec) for details.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If true, allows Cloudflare to transfer in a DNSSEC-signed zone\nincluding signatures from an external provider, without requiring\nCloudflare to sign any records on the fly.\n\nNote that this feature has some limitations.\nSee [Cloudflare as Secondary](https://developers.cloudflare.com/dns/zone-setups/zone-transfers/cloudflare-as-secondary/setup/#dnssec) for details.",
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
    pub struct DnssecDnssecPresigned(pub bool);

    impl ::std::ops::Deref for DnssecDnssecPresigned {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDnssecPresigned> for bool {
        fn from(value: DnssecDnssecPresigned) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnssecDnssecPresigned {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnssecDnssecPresigned {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecDnssecPresigned {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnssecDnssecPresigned {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnssecDnssecPresigned {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnssecDnssecResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dnssec_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/dnssec_dnssec"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecDnssecResponseSingle {
        pub errors: DnssecMessages,
        pub messages: DnssecMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnssecDnssec>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecDnssecResponseSingle {
        pub fn builder() -> crate::dns::builder::DnssecDnssecResponseSingle {
            Default::default()
        }
    }

    ///If true, enables the use of NSEC3 together with DNSSEC on the zone.
    ///Combined with setting dnssec_presigned to true, this enables the use of
    ///NSEC3 records when transferring in from an external provider.
    ///If dnssec_presigned is instead set to false (default), NSEC3 records
    /// will be generated and signed at request time.
    ///
    ///See [DNSSEC with NSEC3](https://developers.cloudflare.com/dns/dnssec/enable-nsec3/) for details.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If true, enables the use of NSEC3 together with DNSSEC on the zone.\nCombined with setting dnssec_presigned to true, this enables the use of\nNSEC3 records when transferring in from an external provider.\nIf dnssec_presigned is instead set to false (default), NSEC3 records will be\ngenerated and signed at request time.\n\nSee [DNSSEC with NSEC3](https://developers.cloudflare.com/dns/dnssec/enable-nsec3/) for details.",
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
    pub struct DnssecDnssecUseNsec3(pub bool);

    impl ::std::ops::Deref for DnssecDnssecUseNsec3 {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDnssecUseNsec3> for bool {
        fn from(value: DnssecDnssecUseNsec3) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnssecDnssecUseNsec3 {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnssecDnssecUseNsec3 {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecDnssecUseNsec3 {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnssecDnssecUseNsec3 {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnssecDnssecUseNsec3 {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Full DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Full DS record.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "example.com. 3600 IN DS 16953 13 2
    /// 48E939042E82C22542CB377B580DFDC52A361CEFDC72E7F9107E2B6BD9306A45"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDs(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDs {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDs> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDs) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDs {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnssecEditDnssecStatusBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "dnssec_multi_signer": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_multi_signer"
    ///    },
    ///    "dnssec_presigned": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_presigned"
    ///    },
    ///    "dnssec_use_nsec3": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_use_nsec3"
    ///    },
    ///    "status": {
    ///      "description": "Status of DNSSEC, based on user-desired state and
    /// presence of necessary records.",
    ///      "examples": [
    ///        "active"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "active",
    ///        "disabled"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecEditDnssecStatusBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_multi_signer: ::std::option::Option<DnssecDnssecMultiSigner>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_presigned: ::std::option::Option<DnssecDnssecPresigned>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_use_nsec3: ::std::option::Option<DnssecDnssecUseNsec3>,
        ///Status of DNSSEC, based on user-desired state and presence of
        /// necessary records.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<DnssecEditDnssecStatusBodyStatus>,
    }

    impl ::std::default::Default for DnssecEditDnssecStatusBody {
        fn default() -> Self {
            Self {
                dnssec_multi_signer: Default::default(),
                dnssec_presigned: Default::default(),
                dnssec_use_nsec3: Default::default(),
                status: Default::default(),
            }
        }
    }

    impl DnssecEditDnssecStatusBody {
        pub fn builder() -> crate::dns::builder::DnssecEditDnssecStatusBody {
            Default::default()
        }
    }

    ///Flag for DNSSEC record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Flag for DNSSEC record.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    257
    ///  ],
    ///  "type": [
    ///    "number",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecFlags(pub ::std::option::Option<f64>);

    impl ::std::ops::Deref for DnssecFlags {
        type Target = ::std::option::Option<f64>;
        fn deref(&self) -> &::std::option::Option<f64> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecFlags> for ::std::option::Option<f64> {
        fn from(value: DnssecFlags) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<f64>> for DnssecFlags {
        fn from(value: ::std::option::Option<f64>) -> Self {
            Self(value)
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
    pub struct DnssecIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnssecIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecIdentifier> for ::std::string::String {
        fn from(value: DnssecIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnssecIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnssecIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnssecIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnssecIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Code for key tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Code for key tag.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    42
    ///  ],
    ///  "type": [
    ///    "number",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecKeyTag(pub ::std::option::Option<f64>);

    impl ::std::ops::Deref for DnssecKeyTag {
        type Target = ::std::option::Option<f64>;
        fn deref(&self) -> &::std::option::Option<f64> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecKeyTag> for ::std::option::Option<f64> {
        fn from(value: DnssecKeyTag) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<f64>> for DnssecKeyTag {
        fn from(value: ::std::option::Option<f64>) -> Self {
            Self(value)
        }
    }

    ///Algorithm key type.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Algorithm key type.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "ECDSAP256SHA256"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecKeyType(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecKeyType {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecKeyType> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecKeyType) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecKeyType {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnssecMessages`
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
    pub struct DnssecMessages(pub ::std::vec::Vec<DnssecMessagesItem>);

    impl ::std::ops::Deref for DnssecMessages {
        type Target = ::std::vec::Vec<DnssecMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnssecMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecMessages> for ::std::vec::Vec<DnssecMessagesItem> {
        fn from(value: DnssecMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnssecMessagesItem>> for DnssecMessages {
        fn from(value: ::std::vec::Vec<DnssecMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DnssecMessagesItem`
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
    pub struct DnssecMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnssecMessagesItemSource>,
    }

    impl DnssecMessagesItem {
        pub fn builder() -> crate::dns::builder::DnssecMessagesItem {
            Default::default()
        }
    }

    ///`DnssecMessagesItemSource`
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
    pub struct DnssecMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnssecMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnssecMessagesItemSource {
        pub fn builder() -> crate::dns::builder::DnssecMessagesItemSource {
            Default::default()
        }
    }

    ///When DNSSEC was last modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When DNSSEC was last modified.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2014-01-01T05:20:00Z"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecModifiedOn(
        pub ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    );

    impl ::std::ops::Deref for DnssecModifiedOn {
        type Target = ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>;
        fn deref(&self) -> &::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecModifiedOn>
        for ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>
    {
        fn from(value: DnssecModifiedOn) -> Self {
            value.0
        }
    }

    ///Public key for DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Public key for DS record.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "oXiGYrSTO+LSCJ3mohc8EP+CzF9KxBj8/ydXJ22pKuZP3VAC3/Md/
    /// k7xZfz470CoRyZJ6gV6vml07IC3d8xqhA=="
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecPublicKey(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecPublicKey {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecPublicKey> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecPublicKey) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecPublicKey {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }
