use crate::cloudforce::types::*;

    ///`CloudforceOnePortScanApiApiResponseCommon`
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
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-port-scan-api_messages"
    ///    },
    ///    "messages": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-port-scan-api_messages"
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
    pub struct CloudforceOnePortScanApiApiResponseCommon {
        pub errors: CloudforceOnePortScanApiMessages,
        pub messages: CloudforceOnePortScanApiMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CloudforceOnePortScanApiApiResponseCommon {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOnePortScanApiApiResponseCommon {
            Default::default()
        }
    }

    ///`CloudforceOnePortScanApiFrequency`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Frequency",
    ///  "description": "Defines the number of days between each scan (0 =
    /// One-off scan).",
    ///  "examples": [
    ///    7
    ///  ],
    ///  "type": "number"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudforceOnePortScanApiFrequency(pub f64);

    impl ::std::ops::Deref for CloudforceOnePortScanApiFrequency {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOnePortScanApiFrequency> for f64 {
        fn from(value: CloudforceOnePortScanApiFrequency) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for CloudforceOnePortScanApiFrequency {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CloudforceOnePortScanApiFrequency {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudforceOnePortScanApiFrequency {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CloudforceOnePortScanApiFrequency {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CloudforceOnePortScanApiFrequency {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Defines a list of IP addresses or CIDR blocks to scan. The maximum
    /// number of total IP addresses allowed is 5000.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "IP List",
    ///  "description": "Defines a list of IP addresses or CIDR blocks to scan.
    /// The maximum number of total IP addresses allowed is 5000.",
    ///  "examples": [
    ///    [
    ///      "1.1.1.1",
    ///      "2606:4700:4700::1111"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "description": "Defines a list of IP addresses or CIDR blocks to
    /// scan. The maximum number of total IP addresses allowed is 5000.",
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudforceOnePortScanApiIps(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for CloudforceOnePortScanApiIps {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOnePortScanApiIps> for ::std::vec::Vec<::std::string::String> {
        fn from(value: CloudforceOnePortScanApiIps) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for CloudforceOnePortScanApiIps {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`CloudforceOnePortScanApiMessages`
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
    pub struct CloudforceOnePortScanApiMessages(
        pub ::std::vec::Vec<CloudforceOnePortScanApiMessagesItem>,
    );

    impl ::std::ops::Deref for CloudforceOnePortScanApiMessages {
        type Target = ::std::vec::Vec<CloudforceOnePortScanApiMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CloudforceOnePortScanApiMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOnePortScanApiMessages>
        for ::std::vec::Vec<CloudforceOnePortScanApiMessagesItem>
    {
        fn from(value: CloudforceOnePortScanApiMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CloudforceOnePortScanApiMessagesItem>>
        for CloudforceOnePortScanApiMessages
    {
        fn from(value: ::std::vec::Vec<CloudforceOnePortScanApiMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CloudforceOnePortScanApiMessagesItem`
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
    pub struct CloudforceOnePortScanApiMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CloudforceOnePortScanApiMessagesItemSource>,
    }

    impl CloudforceOnePortScanApiMessagesItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOnePortScanApiMessagesItem {
            Default::default()
        }
    }

    ///`CloudforceOnePortScanApiMessagesItemSource`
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
    pub struct CloudforceOnePortScanApiMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CloudforceOnePortScanApiMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CloudforceOnePortScanApiMessagesItemSource {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOnePortScanApiMessagesItemSource {
            Default::default()
        }
    }

    ///`CloudforceOnePortScanApiPort`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Port",
    ///  "type": "object",
    ///  "required": [
    ///    "account_id",
    ///    "frequency",
    ///    "ips"
    ///  ],
    ///  "properties": {
    ///    "number": {
    ///      "examples": [
    ///        8080
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "proto": {
    ///      "examples": [
    ///        "tcp"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "status": {
    ///      "examples": [
    ///        "open"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOnePortScanApiPort {
        pub account_id: ::serde_json::Value,
        pub frequency: ::serde_json::Value,
        pub ips: ::serde_json::Value,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub number: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proto: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<::std::string::String>,
    }

    impl CloudforceOnePortScanApiPort {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOnePortScanApiPort {
            Default::default()
        }
    }

    ///Defines a list of ports to scan. Valid values are:"default", "all", or a
    /// comma-separated list of ports or range of ports (e.g. ["1-80", "443"]).
    /// "default" scans the 100 most commonly open ports.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Port List",
    ///  "description": "Defines a list of ports to scan. Valid values
    /// are:\"default\", \"all\", or a comma-separated list of ports or range of
    /// ports (e.g. [\"1-80\", \"443\"]). \"default\" scans the 100 most
    /// commonly open ports.",
    ///  "examples": [
    ///    [
    ///      "default"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "description": "Defines a list of ports to scan. Valid values
    /// are:\"default\", \"all\", or a comma-separated list of ports or range of
    /// ports (e.g. [\"1-80\", \"443\"]). \"default\" scans the 100 most
    /// commonly open ports.",
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudforceOnePortScanApiPorts(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for CloudforceOnePortScanApiPorts {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOnePortScanApiPorts>
        for ::std::vec::Vec<::std::string::String>
    {
        fn from(value: CloudforceOnePortScanApiPorts) -> Self {
            value.0
        }
    }

    ///`CloudforceOnePortScanApiScanConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Config",
    ///  "type": "object",
    ///  "required": [
    ///    "account_id",
    ///    "frequency",
    ///    "id",
    ///    "ips",
    ///    "ports"
    ///  ],
    ///  "properties": {
    ///    "account_id": {
    ///      "examples": [
    ///        "abcd1234abcd1234abcd1234abcd1234"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "frequency": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-port-scan-api_frequency"
    ///    },
    ///    "id": {
    ///      "description": "Defines the Config ID.",
    ///      "examples": [
    ///        "uuid"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ips": {
    ///      "$ref": "#/components/schemas/cloudforce-one-port-scan-api_ips"
    ///    },
    ///    "ports": {
    ///      "$ref": "#/components/schemas/cloudforce-one-port-scan-api_ports"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOnePortScanApiScanConfig {
        pub account_id: ::std::string::String,
        pub frequency: CloudforceOnePortScanApiFrequency,
        ///Defines the Config ID.
        pub id: ::std::string::String,
        pub ips: CloudforceOnePortScanApiIps,
        pub ports: CloudforceOnePortScanApiPorts,
    }

    impl CloudforceOnePortScanApiScanConfig {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOnePortScanApiScanConfig {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_messages"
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
    pub struct CloudforceOneRequestsApiResponseCommon {
        pub errors: CloudforceOneRequestsMessages,
        pub messages: CloudforceOneRequestsMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CloudforceOneRequestsApiResponseCommon {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsApiResponseCommon {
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
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CloudforceOneRequestsIdentifier(::std::string::String);

    impl ::std::ops::Deref for CloudforceOneRequestsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneRequestsIdentifier> for ::std::string::String {
        fn from(value: CloudforceOneRequestsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CloudforceOneRequestsIdentifier {
        type Err = crate::cloudforce::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudforceOneRequestsIdentifier {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CloudforceOneRequestsIdentifier {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CloudforceOneRequestsIdentifier {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CloudforceOneRequestsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::cloudforce::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///List of labels.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Labels",
    ///  "description": "List of labels.",
    ///  "examples": [
    ///    [
    ///      "DoS",
    ///      "CVE"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string"
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudforceOneRequestsLabels(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for CloudforceOneRequestsLabels {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneRequestsLabels> for ::std::vec::Vec<::std::string::String> {
        fn from(value: CloudforceOneRequestsLabels) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for CloudforceOneRequestsLabels {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`CloudforceOneRequestsMessages`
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
    pub struct CloudforceOneRequestsMessages(
        pub ::std::vec::Vec<CloudforceOneRequestsMessagesItem>,
    );

    impl ::std::ops::Deref for CloudforceOneRequestsMessages {
        type Target = ::std::vec::Vec<CloudforceOneRequestsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CloudforceOneRequestsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneRequestsMessages>
        for ::std::vec::Vec<CloudforceOneRequestsMessagesItem>
    {
        fn from(value: CloudforceOneRequestsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CloudforceOneRequestsMessagesItem>>
        for CloudforceOneRequestsMessages
    {
        fn from(value: ::std::vec::Vec<CloudforceOneRequestsMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CloudforceOneRequestsMessagesItem`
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
    pub struct CloudforceOneRequestsMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CloudforceOneRequestsMessagesItemSource>,
    }

    impl CloudforceOneRequestsMessagesItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsMessagesItem {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsMessagesItemSource`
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
    pub struct CloudforceOneRequestsMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CloudforceOneRequestsMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CloudforceOneRequestsMessagesItemSource {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsMessagesItemSource {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsPriorityEdit`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Priority Editable Attributes",
    ///  "type": "object",
    ///  "required": [
    ///    "labels",
    ///    "priority",
    ///    "requirement",
    ///    "tlp"
    ///  ],
    ///  "properties": {
    ///    "labels": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_labels"
    ///    },
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "requirement": {
    ///      "description": "Requirement.",
    ///      "examples": [
    ///        "DoS attacks carried out by CVEs"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "tlp": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_tlp"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsPriorityEdit {
        pub labels: CloudforceOneRequestsLabels,
        ///Priority.
        pub priority: i64,
        ///Requirement.
        pub requirement: ::std::string::String,
        pub tlp: CloudforceOneRequestsTlp,
    }

    impl CloudforceOneRequestsPriorityEdit {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsPriorityEdit {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsPriorityItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Priority Item",
    ///  "type": "object",
    ///  "required": [
    ///    "created",
    ///    "id",
    ///    "labels",
    ///    "priority",
    ///    "requirement",
    ///    "tlp",
    ///    "updated"
    ///  ],
    ///  "properties": {
    ///    "created": {
    ///      "description": "Priority creation time.",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_uuid"
    ///    },
    ///    "labels": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_labels"
    ///    },
    ///    "priority": {
    ///      "description": "Priority.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "requirement": {
    ///      "description": "Requirement.",
    ///      "examples": [
    ///        "DoS attacks carried out by CVEs"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "tlp": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_tlp"
    ///    },
    ///    "updated": {
    ///      "description": "Priority last updated time.",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsPriorityItem {
        ///Priority creation time.
        pub created: CloudforceOneRequestsTime,
        pub id: CloudforceOneRequestsUuid,
        pub labels: CloudforceOneRequestsLabels,
        ///Priority.
        pub priority: i64,
        ///Requirement.
        pub requirement: ::std::string::String,
        pub tlp: CloudforceOneRequestsTlp,
        ///Priority last updated time.
        pub updated: CloudforceOneRequestsTime,
    }

    impl CloudforceOneRequestsPriorityItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsPriorityItem {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsPriorityList`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Priority List Parameters",
    ///  "type": "object",
    ///  "required": [
    ///    "page",
    ///    "per_page"
    ///  ],
    ///  "properties": {
    ///    "page": {
    ///      "description": "Page number of results.",
    ///      "type": "integer"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "integer"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsPriorityList {
        ///Page number of results.
        pub page: i64,
        ///Number of results per page.
        pub per_page: i64,
    }

    impl CloudforceOneRequestsPriorityList {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsPriorityList {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsQuota`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Quota",
    ///  "type": "object",
    ///  "properties": {
    ///    "anniversary_date": {
    ///      "description": "Anniversary date is when annual quota limit is
    /// refreshed.",
    ///      "examples": [
    ///        "2022-04-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "quarter_anniversary_date": {
    ///      "description": "Quarter anniversary date is when quota limit is
    /// refreshed each quarter.",
    ///      "examples": [
    ///        "2022-04-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "quota": {
    ///      "description": "Tokens for the quarter.",
    ///      "examples": [
    ///        120
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "remaining": {
    ///      "description": "Tokens remaining for the quarter.",
    ///      "examples": [
    ///        64
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsQuota {
        ///Anniversary date is when annual quota limit is refreshed.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub anniversary_date: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Quarter anniversary date is when quota limit is refreshed each
        /// quarter.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub quarter_anniversary_date: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Tokens for the quarter.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub quota: ::std::option::Option<i64>,
        ///Tokens remaining for the quarter.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remaining: ::std::option::Option<i64>,
    }

    impl ::std::default::Default for CloudforceOneRequestsQuota {
        fn default() -> Self {
            Self {
                anniversary_date: Default::default(),
                quarter_anniversary_date: Default::default(),
                quota: Default::default(),
                remaining: Default::default(),
            }
        }
    }

    impl CloudforceOneRequestsQuota {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsQuota {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestAssetEdit`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Asset Editable Attributes",
    ///  "type": "object",
    ///  "properties": {
    ///    "source": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_asset-content"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestAssetEdit {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CloudforceOneRequestsAssetContent>,
    }

    impl ::std::default::Default for CloudforceOneRequestsRequestAssetEdit {
        fn default() -> Self {
            Self {
                source: Default::default(),
            }
        }
    }

    impl CloudforceOneRequestsRequestAssetEdit {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestAssetEdit {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestAssetItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Asset Item",
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "created": {
    ///      "description": "Defines the asset creation time.",
    ///      "examples": [
    ///        "2022-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "description": {
    ///      "description": "Asset description.",
    ///      "examples": [
    ///        "example description"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "file_type": {
    ///      "description": "Asset file type.",
    ///      "examples": [
    ///        "docx"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "id": {
    ///      "description": "Asset ID.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "description": "Asset name.",
    ///      "examples": [
    ///        "example.docx"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestAssetItem {
        ///Defines the asset creation time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Asset description.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Asset file type.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub file_type: ::std::option::Option<::std::string::String>,
        ///Asset ID.
        pub id: i64,
        ///Asset name.
        pub name: ::std::string::String,
    }

    impl CloudforceOneRequestsRequestAssetItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestAssetItem {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestAssetList`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Asset List Parameters",
    ///  "type": "object",
    ///  "required": [
    ///    "page",
    ///    "per_page"
    ///  ],
    ///  "properties": {
    ///    "page": {
    ///      "description": "Page number of results.",
    ///      "type": "integer"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "integer"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestAssetList {
        ///Page number of results.
        pub page: i64,
        ///Number of results per page.
        pub per_page: i64,
    }

    impl CloudforceOneRequestsRequestAssetList {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestAssetList {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestConstants`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Constants",
    ///  "type": "object",
    ///  "properties": {
    ///    "priority": {
    ///      "examples": [
    ///        [
    ///          "routine",
    ///          "high",
    ///          "urgent"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/cloudforce-one-requests_priority"
    ///      }
    ///    },
    ///    "status": {
    ///      "examples": [
    ///        [
    ///          "open",
    ///          "accepted",
    ///          "reported",
    ///          "approved",
    ///          "completed",
    ///          "declined"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-status"
    ///      }
    ///    },
    ///    "tlp": {
    ///      "examples": [
    ///        [
    ///          "clear",
    ///          "green",
    ///          "amber",
    ///          "amber-strict",
    ///          "red"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/cloudforce-one-requests_tlp"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestConstants {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub priority: ::std::vec::Vec<CloudforceOneRequestsPriority>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub status: ::std::vec::Vec<CloudforceOneRequestsRequestStatus>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub tlp: ::std::vec::Vec<CloudforceOneRequestsTlp>,
    }

    impl ::std::default::Default for CloudforceOneRequestsRequestConstants {
        fn default() -> Self {
            Self {
                priority: Default::default(),
                status: Default::default(),
                tlp: Default::default(),
            }
        }
    }

    impl CloudforceOneRequestsRequestConstants {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestConstants {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestEdit`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Editable Parameters",
    ///  "type": "object",
    ///  "properties": {
    ///    "content": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-content"
    ///    },
    ///    "priority": {
    ///      "description": "Priority for analyzing the request.",
    ///      "examples": [
    ///        "routine"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "request_type": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_request-type"
    ///    },
    ///    "summary": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-summary"
    ///    },
    ///    "tlp": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_tlp"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestEdit {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<CloudforceOneRequestsRequestContent>,
        ///Priority for analyzing the request.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub request_type: ::std::option::Option<CloudforceOneRequestsRequestType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub summary: ::std::option::Option<CloudforceOneRequestsRequestSummary>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tlp: ::std::option::Option<CloudforceOneRequestsTlp>,
    }

    impl ::std::default::Default for CloudforceOneRequestsRequestEdit {
        fn default() -> Self {
            Self {
                content: Default::default(),
                priority: Default::default(),
                request_type: Default::default(),
                summary: Default::default(),
                tlp: Default::default(),
            }
        }
    }

    impl CloudforceOneRequestsRequestEdit {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestEdit {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Item",
    ///  "type": "object",
    ///  "required": [
    ///    "content",
    ///    "created",
    ///    "id",
    ///    "priority",
    ///    "request",
    ///    "summary",
    ///    "tlp",
    ///    "updated"
    ///  ],
    ///  "properties": {
    ///    "completed": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///    },
    ///    "content": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-content"
    ///    },
    ///    "created": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_uuid"
    ///    },
    ///    "message_tokens": {
    ///      "description": "Tokens for the request messages.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///    },
    ///    "readable_id": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-readable-id"
    ///    },
    ///    "request": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_request-type"
    ///    },
    ///    "status": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-status"
    ///    },
    ///    "summary": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-summary"
    ///    },
    ///    "tlp": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_tlp"
    ///    },
    ///    "tokens": {
    ///      "description": "Tokens for the request.",
    ///      "examples": [
    ///        16
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "updated": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub completed: ::std::option::Option<CloudforceOneRequestsTime>,
        pub content: CloudforceOneRequestsRequestContent,
        pub created: CloudforceOneRequestsTime,
        pub id: CloudforceOneRequestsUuid,
        ///Tokens for the request messages.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub message_tokens: ::std::option::Option<i64>,
        pub priority: CloudforceOneRequestsTime,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub readable_id: ::std::option::Option<CloudforceOneRequestsRequestReadableId>,
        pub request: CloudforceOneRequestsRequestType,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<CloudforceOneRequestsRequestStatus>,
        pub summary: CloudforceOneRequestsRequestSummary,
        pub tlp: CloudforceOneRequestsTlp,
        ///Tokens for the request.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tokens: ::std::option::Option<i64>,
        pub updated: CloudforceOneRequestsTime,
    }

    impl CloudforceOneRequestsRequestItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestItem {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestList`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request List Parameters",
    ///  "type": "object",
    ///  "required": [
    ///    "page",
    ///    "per_page"
    ///  ],
    ///  "properties": {
    ///    "completed_after": {
    ///      "description": "Retrieve requests completed after this time.",
    ///      "examples": [
    ///        "2022-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "completed_before": {
    ///      "description": "Retrieve requests completed before this time.",
    ///      "examples": [
    ///        "2024-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "created_after": {
    ///      "description": "Retrieve requests created after this time.",
    ///      "examples": [
    ///        "2022-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "created_before": {
    ///      "description": "Retrieve requests created before this time.",
    ///      "examples": [
    ///        "2024-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "page": {
    ///      "description": "Page number of results.",
    ///      "type": "integer"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "integer"
    ///    },
    ///    "request_type": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_request-type"
    ///    },
    ///    "sort_by": {
    ///      "description": "Field to sort results by.",
    ///      "examples": [
    ///        "created"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "sort_order": {
    ///      "description": "Sort order (asc or desc).",
    ///      "type": "string",
    ///      "enum": [
    ///        "asc",
    ///        "desc"
    ///      ]
    ///    },
    ///    "status": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-status"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestList {
        ///Retrieve requests completed after this time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub completed_after: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Retrieve requests completed before this time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub completed_before: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Retrieve requests created after this time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_after: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Retrieve requests created before this time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_before: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Page number of results.
        pub page: i64,
        ///Number of results per page.
        pub per_page: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub request_type: ::std::option::Option<CloudforceOneRequestsRequestType>,
        ///Field to sort results by.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sort_by: ::std::option::Option<::std::string::String>,
        ///Sort order (asc or desc).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sort_order: ::std::option::Option<CloudforceOneRequestsRequestListSortOrder>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<CloudforceOneRequestsRequestStatus>,
    }

    impl CloudforceOneRequestsRequestList {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestList {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestListItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request List Item",
    ///  "type": "object",
    ///  "required": [
    ///    "created",
    ///    "id",
    ///    "priority",
    ///    "request",
    ///    "summary",
    ///    "tlp",
    ///    "updated"
    ///  ],
    ///  "properties": {
    ///    "completed": {
    ///      "description": "Request completion time.",
    ///      "examples": [
    ///        "2024-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "created": {
    ///      "description": "Request creation time.",
    ///      "examples": [
    ///        "2022-04-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_uuid"
    ///    },
    ///    "message_tokens": {
    ///      "description": "Tokens for the request messages.",
    ///      "examples": [
    ///        16
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_priority"
    ///    },
    ///    "readable_id": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-readable-id"
    ///    },
    ///    "request": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_request-type"
    ///    },
    ///    "status": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-status"
    ///    },
    ///    "summary": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_request-summary"
    ///    },
    ///    "tlp": {
    ///      "$ref": "#/components/schemas/cloudforce-one-requests_tlp"
    ///    },
    ///    "tokens": {
    ///      "description": "Tokens for the request.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "updated": {
    ///      "description": "Request last updated time.",
    ///      "examples": [
    ///        "2022-04-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestListItem {
        ///Request completion time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub completed: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Request creation time.
        pub created: CloudforceOneRequestsTime,
        pub id: CloudforceOneRequestsUuid,
        ///Tokens for the request messages.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub message_tokens: ::std::option::Option<i64>,
        pub priority: CloudforceOneRequestsPriority,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub readable_id: ::std::option::Option<CloudforceOneRequestsRequestReadableId>,
        pub request: CloudforceOneRequestsRequestType,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<CloudforceOneRequestsRequestStatus>,
        pub summary: CloudforceOneRequestsRequestSummary,
        pub tlp: CloudforceOneRequestsTlp,
        ///Tokens for the request.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tokens: ::std::option::Option<i64>,
        ///Request last updated time.
        pub updated: CloudforceOneRequestsTime,
    }

    impl CloudforceOneRequestsRequestListItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestListItem {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestMessageEdit`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Message Editable Attributes",
    ///  "type": "object",
    ///  "properties": {
    ///    "content": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_message-content"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestMessageEdit {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<CloudforceOneRequestsMessageContent>,
    }

    impl ::std::default::Default for CloudforceOneRequestsRequestMessageEdit {
        fn default() -> Self {
            Self {
                content: Default::default(),
            }
        }
    }

    impl CloudforceOneRequestsRequestMessageEdit {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestMessageEdit {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestMessageItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Message Item",
    ///  "type": "object",
    ///  "required": [
    ///    "author",
    ///    "content",
    ///    "id",
    ///    "is_follow_on_request",
    ///    "updated"
    ///  ],
    ///  "properties": {
    ///    "author": {
    ///      "description": "Author of message.",
    ///      "examples": [
    ///        "user@domain.com"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "content": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-requests_message-content"
    ///    },
    ///    "created": {
    ///      "description": "Defines the message creation time.",
    ///      "examples": [
    ///        "2022-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "description": "Message ID.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "is_follow_on_request": {
    ///      "description": "Whether the message is a follow-on request.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "updated": {
    ///      "description": "Defines the message last updated time.",
    ///      "examples": [
    ///        "2022-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestMessageItem {
        ///Author of message.
        pub author: ::std::string::String,
        pub content: CloudforceOneRequestsMessageContent,
        ///Defines the message creation time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Message ID.
        pub id: i64,
        ///Whether the message is a follow-on request.
        pub is_follow_on_request: bool,
        ///Defines the message last updated time.
        pub updated: CloudforceOneRequestsTime,
    }

    impl CloudforceOneRequestsRequestMessageItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestMessageItem {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestMessageList`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Message List Parameters",
    ///  "type": "object",
    ///  "required": [
    ///    "page",
    ///    "per_page"
    ///  ],
    ///  "properties": {
    ///    "after": {
    ///      "description": "Retrieve mes  ges created after this time.",
    ///      "examples": [
    ///        "2022-01-01T00:00:Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "before": {
    ///      "description": "Retrieve messages created before this time.",
    ///      "examples": [
    ///        "2024-01-01T00:00:00Z"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudforce-one-requests_time"
    ///        }
    ///      ]
    ///    },
    ///    "page": {
    ///      "description": "Page number of results.",
    ///      "type": "integer"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "integer"
    ///    },
    ///    "sort_by": {
    ///      "description": "Field to sort results by.",
    ///      "examples": [
    ///        "created"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "sort_order": {
    ///      "description": "Sort order (asc or desc).",
    ///      "type": "string",
    ///      "enum": [
    ///        "asc",
    ///        "desc"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneRequestsRequestMessageList {
        ///Retrieve mes  ges created after this time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub after: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Retrieve messages created before this time.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub before: ::std::option::Option<CloudforceOneRequestsTime>,
        ///Page number of results.
        pub page: i64,
        ///Number of results per page.
        pub per_page: i64,
        ///Field to sort results by.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sort_by: ::std::option::Option<::std::string::String>,
        ///Sort order (asc or desc).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sort_order: ::std::option::Option<CloudforceOneRequestsRequestMessageListSortOrder>,
    }

    impl CloudforceOneRequestsRequestMessageList {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneRequestsRequestMessageList {
            Default::default()
        }
    }

    ///`CloudforceOneRequestsRequestTypes`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Request Types",
    ///  "examples": [
    ///    [
    ///      "Indicators of Compromise",
    ///      "Victomology"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "description": "Request Types.",
    ///    "type": "string",
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudforceOneRequestsRequestTypes(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for CloudforceOneRequestsRequestTypes {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneRequestsRequestTypes>
        for ::std::vec::Vec<::std::string::String>
    {
        fn from(value: CloudforceOneRequestsRequestTypes) -> Self {
            value.0
        }
    }

    ///`CloudforceOneRequestsTime`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "2022-04-01T05:20:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudforceOneRequestsTime(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for CloudforceOneRequestsTime {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneRequestsTime> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: CloudforceOneRequestsTime) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for CloudforceOneRequestsTime {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CloudforceOneRequestsTime {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudforceOneRequestsTime {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CloudforceOneRequestsTime {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CloudforceOneRequestsTime {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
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
    ///  "maxLength": 36
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CloudforceOneRequestsUuid(::std::string::String);

    impl ::std::ops::Deref for CloudforceOneRequestsUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneRequestsUuid> for ::std::string::String {
        fn from(value: CloudforceOneRequestsUuid) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CloudforceOneRequestsUuid {
        type Err = crate::cloudforce::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudforceOneRequestsUuid {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CloudforceOneRequestsUuid {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CloudforceOneRequestsUuid {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CloudforceOneRequestsUuid {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::cloudforce::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CloudforceOneWhoisApiResponseCommon`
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
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-whois_schemas-messages"
    ///    },
    ///    "messages": {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-whois_schemas-messages"
    ///    },
    ///    "success": {
    ///      "description": "Returns a boolean for the success/failure of the
    /// API call.",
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
    pub struct CloudforceOneWhoisApiResponseCommon {
        pub errors: CloudforceOneWhoisSchemasMessages,
        pub messages: CloudforceOneWhoisSchemasMessages,
        ///Returns a boolean for the success/failure of the API call.
        pub success: bool,
    }

    impl CloudforceOneWhoisApiResponseCommon {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisApiResponseCommon {
            Default::default()
        }
    }

    ///`CloudforceOneWhoisApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/cloudforce-one-whois_messages"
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
    ///          "$ref": "#/components/schemas/cloudforce-one-whois_messages"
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
    ///      "description": "Returns a boolean for the success/failure of the
    /// API call.",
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
    pub struct CloudforceOneWhoisApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<CloudforceOneWhoisApiResponseCommonFailureErrorsItem>,
        pub messages: CloudforceOneWhoisMessages,
        pub result: (),
        ///Returns a boolean for the success/failure of the API call.
        pub success: bool,
    }

    impl CloudforceOneWhoisApiResponseCommonFailure {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`CloudforceOneWhoisApiResponseCommonFailureErrorsItem`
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
    pub struct CloudforceOneWhoisApiResponseCommonFailureErrorsItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl CloudforceOneWhoisApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`CloudforceOneWhoisApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-whois_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudforceOneWhoisApiResponseSingle(pub CloudforceOneWhoisApiResponseCommon);

    impl ::std::ops::Deref for CloudforceOneWhoisApiResponseSingle {
        type Target = CloudforceOneWhoisApiResponseCommon;
        fn deref(&self) -> &CloudforceOneWhoisApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneWhoisApiResponseSingle>
        for CloudforceOneWhoisApiResponseCommon
    {
        fn from(value: CloudforceOneWhoisApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<CloudforceOneWhoisApiResponseCommon>
        for CloudforceOneWhoisApiResponseSingle
    {
        fn from(value: CloudforceOneWhoisApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///Use to uniquely identify or reference the resource.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use to uniquely identify or reference the resource.",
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
    pub struct CloudforceOneWhoisIdentifier(::std::string::String);

    impl ::std::ops::Deref for CloudforceOneWhoisIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneWhoisIdentifier> for ::std::string::String {
        fn from(value: CloudforceOneWhoisIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CloudforceOneWhoisIdentifier {
        type Err = crate::cloudforce::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudforceOneWhoisIdentifier {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CloudforceOneWhoisIdentifier {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CloudforceOneWhoisIdentifier {
        type Error = crate::cloudforce::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudforce::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CloudforceOneWhoisIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::cloudforce::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CloudforceOneWhoisMessages`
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
    pub struct CloudforceOneWhoisMessages(pub ::std::vec::Vec<CloudforceOneWhoisMessagesItem>);

    impl ::std::ops::Deref for CloudforceOneWhoisMessages {
        type Target = ::std::vec::Vec<CloudforceOneWhoisMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CloudforceOneWhoisMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneWhoisMessages>
        for ::std::vec::Vec<CloudforceOneWhoisMessagesItem>
    {
        fn from(value: CloudforceOneWhoisMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CloudforceOneWhoisMessagesItem>>
        for CloudforceOneWhoisMessages
    {
        fn from(value: ::std::vec::Vec<CloudforceOneWhoisMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CloudforceOneWhoisMessagesItem`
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
    pub struct CloudforceOneWhoisMessagesItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl CloudforceOneWhoisMessagesItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisMessagesItem {
            Default::default()
        }
    }

    ///`CloudforceOneWhoisSchemasMessages`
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
    pub struct CloudforceOneWhoisSchemasMessages(
        pub ::std::vec::Vec<CloudforceOneWhoisSchemasMessagesItem>,
    );

    impl ::std::ops::Deref for CloudforceOneWhoisSchemasMessages {
        type Target = ::std::vec::Vec<CloudforceOneWhoisSchemasMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CloudforceOneWhoisSchemasMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CloudforceOneWhoisSchemasMessages>
        for ::std::vec::Vec<CloudforceOneWhoisSchemasMessagesItem>
    {
        fn from(value: CloudforceOneWhoisSchemasMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CloudforceOneWhoisSchemasMessagesItem>>
        for CloudforceOneWhoisSchemasMessages
    {
        fn from(value: ::std::vec::Vec<CloudforceOneWhoisSchemasMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CloudforceOneWhoisSchemasMessagesItem`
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
    pub struct CloudforceOneWhoisSchemasMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CloudforceOneWhoisSchemasMessagesItemSource>,
    }

    impl CloudforceOneWhoisSchemasMessagesItem {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisSchemasMessagesItem {
            Default::default()
        }
    }

    ///`CloudforceOneWhoisSchemasMessagesItemSource`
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
    pub struct CloudforceOneWhoisSchemasMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CloudforceOneWhoisSchemasMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CloudforceOneWhoisSchemasMessagesItemSource {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisSchemasMessagesItemSource {
            Default::default()
        }
    }

    ///`CloudforceOneWhoisSchemasSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/cloudforce-one-whois_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "allOf": [
    ///            {
    ///              "$ref": "#/components/schemas/cloudforce-one-whois_whois"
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
    pub struct CloudforceOneWhoisSchemasSingleResponse {
        pub errors: CloudforceOneWhoisSchemasMessages,
        pub messages: CloudforceOneWhoisSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CloudforceOneWhoisWhois>,
        ///Returns a boolean for the success/failure of the API call.
        pub success: bool,
    }

    impl CloudforceOneWhoisSchemasSingleResponse {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisSchemasSingleResponse {
            Default::default()
        }
    }

    ///`CloudforceOneWhoisWhois`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dnssec",
    ///    "domain",
    ///    "extension",
    ///    "found",
    ///    "nameservers",
    ///    "punycode",
    ///    "registrant",
    ///    "registrar"
    ///  ],
    ///  "properties": {
    ///    "administrative_city": {
    ///      "type": "string"
    ///    },
    ///    "administrative_country": {
    ///      "type": "string"
    ///    },
    ///    "administrative_email": {
    ///      "type": "string"
    ///    },
    ///    "administrative_fax": {
    ///      "type": "string"
    ///    },
    ///    "administrative_fax_ext": {
    ///      "type": "string"
    ///    },
    ///    "administrative_id": {
    ///      "type": "string"
    ///    },
    ///    "administrative_name": {
    ///      "type": "string"
    ///    },
    ///    "administrative_org": {
    ///      "type": "string"
    ///    },
    ///    "administrative_phone": {
    ///      "type": "string"
    ///    },
    ///    "administrative_phone_ext": {
    ///      "type": "string"
    ///    },
    ///    "administrative_postal_code": {
    ///      "type": "string"
    ///    },
    ///    "administrative_province": {
    ///      "type": "string"
    ///    },
    ///    "administrative_referral_url": {
    ///      "type": "string"
    ///    },
    ///    "administrative_street": {
    ///      "type": "string"
    ///    },
    ///    "billing_city": {
    ///      "type": "string"
    ///    },
    ///    "billing_country": {
    ///      "type": "string"
    ///    },
    ///    "billing_email": {
    ///      "type": "string"
    ///    },
    ///    "billing_fax": {
    ///      "type": "string"
    ///    },
    ///    "billing_fax_ext": {
    ///      "type": "string"
    ///    },
    ///    "billing_id": {
    ///      "type": "string"
    ///    },
    ///    "billing_name": {
    ///      "type": "string"
    ///    },
    ///    "billing_org": {
    ///      "type": "string"
    ///    },
    ///    "billing_phone": {
    ///      "type": "string"
    ///    },
    ///    "billing_phone_ext": {
    ///      "type": "string"
    ///    },
    ///    "billing_postal_code": {
    ///      "type": "string"
    ///    },
    ///    "billing_province": {
    ///      "type": "string"
    ///    },
    ///    "billing_referral_url": {
    ///      "type": "string"
    ///    },
    ///    "billing_street": {
    ///      "type": "string"
    ///    },
    ///    "created_date": {
    ///      "examples": [
    ///        "2009-02-17T22:07:54.000Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "created_date_raw": {
    ///      "examples": [
    ///        "2009-02-17T22:07:54Z"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "dnssec": {
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "domain": {
    ///      "$ref": "#/components/schemas/cloudforce-one-whois_domain_name"
    ///    },
    ///    "expiration_date": {
    ///      "examples": [
    ///        "2033-02-17T22:07:54.000Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "expiration_date_raw": {
    ///      "examples": [
    ///        "2033-02-17T22:07:54Z"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "extension": {
    ///      "examples": [
    ///        "com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "found": {
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "examples": [
    ///        "1542998887_DOMAIN_COM-VRSN"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "nameservers": {
    ///      "examples": [
    ///        [
    ///          "ns3.cloudflare.com",
    ///          "ns4.cloudflare.com",
    ///          "ns5.cloudflare.com",
    ///          "ns6.cloudflare.com",
    ///          "ns7.cloudflare.com"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "punycode": {
    ///      "examples": [
    ///        "cloudflare.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "registrant": {
    ///      "type": "string"
    ///    },
    ///    "registrant_city": {
    ///      "type": "string"
    ///    },
    ///    "registrant_country": {
    ///      "type": "string"
    ///    },
    ///    "registrant_email": {
    ///      "type": "string"
    ///    },
    ///    "registrant_fax": {
    ///      "type": "string"
    ///    },
    ///    "registrant_fax_ext": {
    ///      "type": "string"
    ///    },
    ///    "registrant_id": {
    ///      "type": "string"
    ///    },
    ///    "registrant_name": {
    ///      "type": "string"
    ///    },
    ///    "registrant_org": {
    ///      "type": "string"
    ///    },
    ///    "registrant_phone": {
    ///      "type": "string"
    ///    },
    ///    "registrant_phone_ext": {
    ///      "type": "string"
    ///    },
    ///    "registrant_postal_code": {
    ///      "type": "string"
    ///    },
    ///    "registrant_province": {
    ///      "type": "string"
    ///    },
    ///    "registrant_referral_url": {
    ///      "type": "string"
    ///    },
    ///    "registrant_street": {
    ///      "type": "string"
    ///    },
    ///    "registrar": {
    ///      "examples": [
    ///        "Cloudflare, Inc."
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "registrar_city": {
    ///      "type": "string"
    ///    },
    ///    "registrar_country": {
    ///      "type": "string"
    ///    },
    ///    "registrar_email": {
    ///      "type": "string"
    ///    },
    ///    "registrar_fax": {
    ///      "type": "string"
    ///    },
    ///    "registrar_fax_ext": {
    ///      "type": "string"
    ///    },
    ///    "registrar_id": {
    ///      "type": "string"
    ///    },
    ///    "registrar_name": {
    ///      "type": "string"
    ///    },
    ///    "registrar_org": {
    ///      "type": "string"
    ///    },
    ///    "registrar_phone": {
    ///      "type": "string"
    ///    },
    ///    "registrar_phone_ext": {
    ///      "type": "string"
    ///    },
    ///    "registrar_postal_code": {
    ///      "type": "string"
    ///    },
    ///    "registrar_province": {
    ///      "type": "string"
    ///    },
    ///    "registrar_referral_url": {
    ///      "type": "string"
    ///    },
    ///    "registrar_street": {
    ///      "type": "string"
    ///    },
    ///    "status": {
    ///      "examples": [
    ///        [
    ///          "clientdeleteprohibited",
    ///          "clienttransferprohibited",
    ///          "clientupdateprohibited",
    ///          "serverdeleteprohibited",
    ///          "servertransferprohibited",
    ///          "serverupdateprohibited"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "technical_city": {
    ///      "type": "string"
    ///    },
    ///    "technical_country": {
    ///      "type": "string"
    ///    },
    ///    "technical_email": {
    ///      "type": "string"
    ///    },
    ///    "technical_fax": {
    ///      "type": "string"
    ///    },
    ///    "technical_fax_ext": {
    ///      "type": "string"
    ///    },
    ///    "technical_id": {
    ///      "type": "string"
    ///    },
    ///    "technical_name": {
    ///      "type": "string"
    ///    },
    ///    "technical_org": {
    ///      "type": "string"
    ///    },
    ///    "technical_phone": {
    ///      "type": "string"
    ///    },
    ///    "technical_phone_ext": {
    ///      "type": "string"
    ///    },
    ///    "technical_postal_code": {
    ///      "type": "string"
    ///    },
    ///    "technical_province": {
    ///      "type": "string"
    ///    },
    ///    "technical_referral_url": {
    ///      "type": "string"
    ///    },
    ///    "technical_street": {
    ///      "type": "string"
    ///    },
    ///    "updated_date": {
    ///      "examples": [
    ///        "2024-01-09T16:45:28.000Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "updated_date_raw": {
    ///      "examples": [
    ///        "2024-01-09T16:45:28Z"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "whois_server": {
    ///      "examples": [
    ///        "whois.cloudflare.com"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudforceOneWhoisWhois {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_city: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_country: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_email: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_fax: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_fax_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_org: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_phone: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_phone_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_postal_code: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_province: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_referral_url: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub administrative_street: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_city: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_country: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_email: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_fax: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_fax_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_org: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_phone: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_phone_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_postal_code: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_province: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_referral_url: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub billing_street: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_date_raw: ::std::option::Option<::std::string::String>,
        pub dnssec: bool,
        pub domain: CloudforceOneWhoisDomainName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expiration_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expiration_date_raw: ::std::option::Option<::std::string::String>,
        pub extension: ::std::string::String,
        pub found: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::std::string::String>,
        pub nameservers: ::std::vec::Vec<::std::string::String>,
        pub punycode: ::std::string::String,
        pub registrant: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_city: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_country: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_email: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_fax: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_fax_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_org: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_phone: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_phone_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_postal_code: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_province: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_referral_url: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrant_street: ::std::option::Option<::std::string::String>,
        pub registrar: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_city: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_country: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_email: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_fax: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_fax_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_org: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_phone: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_phone_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_postal_code: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_province: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_referral_url: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub registrar_street: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub status: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_city: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_country: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_email: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_fax: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_fax_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_org: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_phone: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_phone_ext: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_postal_code: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_province: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_referral_url: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technical_street: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub updated_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub updated_date_raw: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub whois_server: ::std::option::Option<::std::string::String>,
    }

    impl CloudforceOneWhoisWhois {
        pub fn builder() -> crate::cloudforce::builder::CloudforceOneWhoisWhois {
            Default::default()
        }
    }
