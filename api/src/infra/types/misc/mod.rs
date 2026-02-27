use crate::infra::types::*;

    ///Account identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "account_id",
    ///  "description": "Account identifier",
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
    pub struct InfraAccountTag(::std::string::String);

    impl ::std::ops::Deref for InfraAccountTag {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<InfraAccountTag> for ::std::string::String {
        fn from(value: InfraAccountTag) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for InfraAccountTag {
        type Err = crate::infra::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::infra::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for InfraAccountTag {
        type Error = crate::infra::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::infra::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for InfraAccountTag {
        type Error = crate::infra::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::infra::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for InfraAccountTag {
        type Error = crate::infra::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::infra::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for InfraAccountTag {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::infra::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`InfraApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/infra_api-response-common"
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
    pub struct InfraApiResponseCollection {
        pub errors: InfraMessages,
        pub messages: InfraMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<InfraApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl InfraApiResponseCollection {
        pub fn builder() -> crate::infra::builder::InfraApiResponseCollection {
            Default::default()
        }
    }

    ///`InfraApiResponseCollectionResultInfo`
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
    pub struct InfraApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for InfraApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl InfraApiResponseCollectionResultInfo {
        pub fn builder() -> crate::infra::builder::InfraApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`InfraApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/infra_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/infra_messages"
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
    pub struct InfraApiResponseCommon {
        pub errors: InfraMessages,
        pub messages: InfraMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl InfraApiResponseCommon {
        pub fn builder() -> crate::infra::builder::InfraApiResponseCommon {
            Default::default()
        }
    }

    ///`InfraApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/infra_messages"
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
    ///          "$ref": "#/components/schemas/infra_messages"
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
    pub struct InfraApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<InfraApiResponseCommonFailureErrorsItem>,
        pub messages: InfraMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl InfraApiResponseCommonFailure {
        pub fn builder() -> crate::infra::builder::InfraApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`InfraApiResponseCommonFailureErrorsItem`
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
    pub struct InfraApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<InfraApiResponseCommonFailureErrorsItemSource>,
    }

    impl InfraApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::infra::builder::InfraApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`InfraApiResponseCommonFailureErrorsItemSource`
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
    pub struct InfraApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for InfraApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl InfraApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::infra::builder::InfraApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`InfraApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/infra_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct InfraApiResponseSingle(pub InfraApiResponseCommon);

    impl ::std::ops::Deref for InfraApiResponseSingle {
        type Target = InfraApiResponseCommon;
        fn deref(&self) -> &InfraApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<InfraApiResponseSingle> for InfraApiResponseCommon {
        fn from(value: InfraApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<InfraApiResponseCommon> for InfraApiResponseSingle {
        fn from(value: InfraApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`InfraConnectivityServiceArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/infra_ServiceConfig"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct InfraConnectivityServiceArray(pub ::std::vec::Vec<InfraServiceConfig>);

    impl ::std::ops::Deref for InfraConnectivityServiceArray {
        type Target = ::std::vec::Vec<InfraServiceConfig>;
        fn deref(&self) -> &::std::vec::Vec<InfraServiceConfig> {
            &self.0
        }
    }

    impl ::std::convert::From<InfraConnectivityServiceArray> for ::std::vec::Vec<InfraServiceConfig> {
        fn from(value: InfraConnectivityServiceArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<InfraServiceConfig>> for InfraConnectivityServiceArray {
        fn from(value: ::std::vec::Vec<InfraServiceConfig>) -> Self {
            Self(value)
        }
    }

    ///`InfraDualStackHost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "ipv4": "10.0.0.1",
    ///      "ipv6": "fe80::1",
    ///      "network": {
    ///        "tunnel_id": "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "ipv4",
    ///    "ipv6",
    ///    "network"
    ///  ],
    ///  "properties": {
    ///    "ipv4": {
    ///      "examples": [
    ///        "10.0.0.1"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ipv6": {
    ///      "examples": [
    ///        "fe80::1"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "network": {
    ///      "$ref": "#/components/schemas/infra_Network"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraDualStackHost {
        pub ipv4: ::std::string::String,
        pub ipv6: ::std::string::String,
        pub network: InfraNetwork,
    }

    impl InfraDualStackHost {
        pub fn builder() -> crate::infra::builder::InfraDualStackHost {
            Default::default()
        }
    }

    ///`InfraHostnameHost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "hostname": "example.com",
    ///      "resolver_network": {
    ///        "resolver_ips": [
    ///          "10.0.0.1"
    ///        ],
    ///        "tunnel_id": "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "hostname",
    ///    "resolver_network"
    ///  ],
    ///  "properties": {
    ///    "hostname": {
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "resolver_network": {
    ///      "$ref": "#/components/schemas/infra_ResolverNetwork"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraHostnameHost {
        pub hostname: ::std::string::String,
        pub resolver_network: InfraResolverNetwork,
    }

    impl InfraHostnameHost {
        pub fn builder() -> crate::infra::builder::InfraHostnameHost {
            Default::default()
        }
    }

    ///`InfraHttpServiceConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "host": {
    ///        "ipv4": "10.0.0.1",
    ///        "network": {
    ///          "tunnel_id": "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///        }
    ///      },
    ///      "http_port": 8080,
    ///      "https_port": 8443,
    ///      "name": "web-app",
    ///      "type": "http"
    ///    }
    ///  ],
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/infra_ServiceCommon"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "http_port": {
    ///          "examples": [
    ///            8080
    ///          ],
    ///          "type": [
    ///            "integer",
    ///            "null"
    ///          ],
    ///          "format": "int32",
    ///          "minimum": 1.0
    ///        },
    ///        "https_port": {
    ///          "examples": [
    ///            8443
    ///          ],
    ///          "type": [
    ///            "integer",
    ///            "null"
    ///          ],
    ///          "format": "int32",
    ///          "minimum": 1.0
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraHttpServiceConfig {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub host: InfraServiceHost,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub http_port: ::std::option::Option<::std::num::NonZeroU32>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub https_port: ::std::option::Option<::std::num::NonZeroU32>,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub service_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(rename = "type")]
        pub type_: InfraServiceType,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    }

    impl InfraHttpServiceConfig {
        pub fn builder() -> crate::infra::builder::InfraHttpServiceConfig {
            Default::default()
        }
    }

    ///`InfraIPv4Host`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "ipv4": "10.0.0.1",
    ///      "network": {
    ///        "tunnel_id": "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "ipv4",
    ///    "network"
    ///  ],
    ///  "properties": {
    ///    "ipv4": {
    ///      "examples": [
    ///        "10.0.0.1"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "network": {
    ///      "$ref": "#/components/schemas/infra_Network"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraIPv4Host {
        pub ipv4: ::std::string::String,
        pub network: InfraNetwork,
    }

    impl InfraIPv4Host {
        pub fn builder() -> crate::infra::builder::InfraIPv4Host {
            Default::default()
        }
    }

    ///`InfraIPv6Host`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "ipv6": "fe80::1",
    ///      "network": {
    ///        "tunnel_id": "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "ipv6",
    ///    "network"
    ///  ],
    ///  "properties": {
    ///    "ipv6": {
    ///      "examples": [
    ///        "fe80::1"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "network": {
    ///      "$ref": "#/components/schemas/infra_Network"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraIPv6Host {
        pub ipv6: ::std::string::String,
        pub network: InfraNetwork,
    }

    impl InfraIPv6Host {
        pub fn builder() -> crate::infra::builder::InfraIPv6Host {
            Default::default()
        }
    }

    ///The IPv4/IPv6 address that identifies where to reach a target
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The IPv4/IPv6 address that identifies where to reach a
    /// target",
    ///  "type": "object",
    ///  "properties": {
    ///    "ipv4": {
    ///      "description": "The target's IPv4 address",
    ///      "type": "object",
    ///      "properties": {
    ///        "ip_addr": {
    ///          "description": "IP address of the target",
    ///          "examples": [
    ///            "187.26.29.249"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        },
    ///        "virtual_network_id": {
    ///          "description": "(optional) Private virtual network identifier
    /// for the target. If omitted, the default virtual network ID will be
    /// used.",
    ///          "examples": [
    ///            "c77b744e-acc8-428f-9257-6878c046ed55"
    ///          ],
    ///          "type": "string",
    ///          "format": "uuid",
    ///          "x-auditable": true,
    ///          "x-stainless-terraform-configurability": "computed_optional"
    ///        }
    ///      }
    ///    },
    ///    "ipv6": {
    ///      "description": "The target's IPv6 address",
    ///      "type": "object",
    ///      "properties": {
    ///        "ip_addr": {
    ///          "description": "IP address of the target",
    ///          "examples": [
    ///            "64c0:64e8:f0b4:8dbf:7104:72b0:ec8f:f5e0"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        },
    ///        "virtual_network_id": {
    ///          "description": "(optional) Private virtual network identifier
    /// for the target. If omitted, the default virtual network ID will be
    /// used.",
    ///          "examples": [
    ///            "c77b744e-acc8-428f-9257-6878c046ed55"
    ///          ],
    ///          "type": "string",
    ///          "format": "uuid",
    ///          "x-auditable": true,
    ///          "x-stainless-terraform-configurability": "computed_optional"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraIpInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv4: ::std::option::Option<InfraIpInfoIpv4>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ipv6: ::std::option::Option<InfraIpInfoIpv6>,
    }

    impl ::std::default::Default for InfraIpInfo {
        fn default() -> Self {
            Self {
                ipv4: Default::default(),
                ipv6: Default::default(),
            }
        }
    }

    impl InfraIpInfo {
        pub fn builder() -> crate::infra::builder::InfraIpInfo {
            Default::default()
        }
    }

    ///The target's IPv4 address
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The target's IPv4 address",
    ///  "type": "object",
    ///  "properties": {
    ///    "ip_addr": {
    ///      "description": "IP address of the target",
    ///      "examples": [
    ///        "187.26.29.249"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "virtual_network_id": {
    ///      "description": "(optional) Private virtual network identifier for the target. If omitted, the default virtual network ID will be used.",
    ///      "examples": [
    ///        "c77b744e-acc8-428f-9257-6878c046ed55"
    ///      ],
    ///      "type": "string",
    ///      "format": "uuid",
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "computed_optional"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraIpInfoIpv4 {
        ///IP address of the target
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ip_addr: ::std::option::Option<::std::string::String>,
        ///(optional) Private virtual network identifier for the target. If
        /// omitted, the default virtual network ID will be used.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub virtual_network_id: ::std::option::Option<::uuid::Uuid>,
    }

    impl ::std::default::Default for InfraIpInfoIpv4 {
        fn default() -> Self {
            Self {
                ip_addr: Default::default(),
                virtual_network_id: Default::default(),
            }
        }
    }

    impl InfraIpInfoIpv4 {
        pub fn builder() -> crate::infra::builder::InfraIpInfoIpv4 {
            Default::default()
        }
    }

    ///The target's IPv6 address
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The target's IPv6 address",
    ///  "type": "object",
    ///  "properties": {
    ///    "ip_addr": {
    ///      "description": "IP address of the target",
    ///      "examples": [
    ///        "64c0:64e8:f0b4:8dbf:7104:72b0:ec8f:f5e0"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "virtual_network_id": {
    ///      "description": "(optional) Private virtual network identifier for the target. If omitted, the default virtual network ID will be used.",
    ///      "examples": [
    ///        "c77b744e-acc8-428f-9257-6878c046ed55"
    ///      ],
    ///      "type": "string",
    ///      "format": "uuid",
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "computed_optional"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraIpInfoIpv6 {
        ///IP address of the target
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ip_addr: ::std::option::Option<::std::string::String>,
        ///(optional) Private virtual network identifier for the target. If
        /// omitted, the default virtual network ID will be used.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub virtual_network_id: ::std::option::Option<::uuid::Uuid>,
    }

    impl ::std::default::Default for InfraIpInfoIpv6 {
        fn default() -> Self {
            Self {
                ip_addr: Default::default(),
                virtual_network_id: Default::default(),
            }
        }
    }

    impl InfraIpInfoIpv6 {
        pub fn builder() -> crate::infra::builder::InfraIpInfoIpv6 {
            Default::default()
        }
    }

    ///`InfraMessages`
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
    pub struct InfraMessages(pub ::std::vec::Vec<InfraMessagesItem>);

    impl ::std::ops::Deref for InfraMessages {
        type Target = ::std::vec::Vec<InfraMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<InfraMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<InfraMessages> for ::std::vec::Vec<InfraMessagesItem> {
        fn from(value: InfraMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<InfraMessagesItem>> for InfraMessages {
        fn from(value: ::std::vec::Vec<InfraMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`InfraMessagesItem`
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
    pub struct InfraMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<InfraMessagesItemSource>,
    }

    impl InfraMessagesItem {
        pub fn builder() -> crate::infra::builder::InfraMessagesItem {
            Default::default()
        }
    }

    ///`InfraMessagesItemSource`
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
    pub struct InfraMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for InfraMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl InfraMessagesItemSource {
        pub fn builder() -> crate::infra::builder::InfraMessagesItemSource {
            Default::default()
        }
    }

    ///`InfraNetwork`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "tunnel_id"
    ///  ],
    ///  "properties": {
    ///    "tunnel_id": {
    ///      "examples": [
    ///        "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///      ],
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraNetwork {
        pub tunnel_id: ::uuid::Uuid,
    }

    impl InfraNetwork {
        pub fn builder() -> crate::infra::builder::InfraNetwork {
            Default::default()
        }
    }

    ///`InfraResolverNetwork`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "tunnel_id"
    ///  ],
    ///  "properties": {
    ///    "resolver_ips": {
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "tunnel_id": {
    ///      "examples": [
    ///        "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///      ],
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraResolverNetwork {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resolver_ips: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        pub tunnel_id: ::uuid::Uuid,
    }

    impl InfraResolverNetwork {
        pub fn builder() -> crate::infra::builder::InfraResolverNetwork {
            Default::default()
        }
    }

    ///`InfraServiceCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "host",
    ///    "name",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2024-01-15T09:30:00Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "host": {
    ///      "$ref": "#/components/schemas/infra_ServiceHost"
    ///    },
    ///    "name": {
    ///      "examples": [
    ///        "web-server"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "service_id": {
    ///      "readOnly": true,
    ///      "examples": [
    ///        "550e8400-e29b-41d4-a716-446655440000"
    ///      ],
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "type": {
    ///      "$ref": "#/components/schemas/infra_ServiceType"
    ///    },
    ///    "updated_at": {
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2024-01-15T10:45:00Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraServiceCommon {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub host: InfraServiceHost,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub service_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(rename = "type")]
        pub type_: InfraServiceType,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    }

    impl InfraServiceCommon {
        pub fn builder() -> crate::infra::builder::InfraServiceCommon {
            Default::default()
        }
    }

    ///`InfraServiceConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/infra_HttpServiceConfig"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct InfraServiceConfig(pub InfraHttpServiceConfig);

    impl ::std::ops::Deref for InfraServiceConfig {
        type Target = InfraHttpServiceConfig;
        fn deref(&self) -> &InfraHttpServiceConfig {
            &self.0
        }
    }

    impl ::std::convert::From<InfraServiceConfig> for InfraHttpServiceConfig {
        fn from(value: InfraServiceConfig) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<InfraHttpServiceConfig> for InfraServiceConfig {
        fn from(value: InfraHttpServiceConfig) -> Self {
            Self(value)
        }
    }

    ///`InfraServiceHost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/infra_IPv4Host"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/infra_IPv6Host"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/infra_DualStackHost"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/infra_HostnameHost"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum InfraServiceHost {
        IPv4Host(InfraIPv4Host),
        IPv6Host(InfraIPv6Host),
        DualStackHost(InfraDualStackHost),
        HostnameHost(InfraHostnameHost),
    }

    impl ::std::convert::From<InfraIPv4Host> for InfraServiceHost {
        fn from(value: InfraIPv4Host) -> Self {
            Self::IPv4Host(value)
        }
    }

    impl ::std::convert::From<InfraIPv6Host> for InfraServiceHost {
        fn from(value: InfraIPv6Host) -> Self {
            Self::IPv6Host(value)
        }
    }

    impl ::std::convert::From<InfraDualStackHost> for InfraServiceHost {
        fn from(value: InfraDualStackHost) -> Self {
            Self::DualStackHost(value)
        }
    }

    impl ::std::convert::From<InfraHostnameHost> for InfraServiceHost {
        fn from(value: InfraHostnameHost) -> Self {
            Self::HostnameHost(value)
        }
    }

    ///`InfraTarget`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "hostname",
    ///    "id",
    ///    "ip",
    ///    "modified_at"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "description": "Date and time at which the target was created",
    ///      "examples": [
    ///        "2019-08-24T14:15:22Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "hostname": {
    ///      "description": "A non-unique field that refers to a target",
    ///      "examples": [
    ///        "infra-access-target"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/infra_TargetId"
    ///    },
    ///    "ip": {
    ///      "$ref": "#/components/schemas/infra_IPInfo"
    ///    },
    ///    "modified_at": {
    ///      "description": "Date and time at which the target was modified",
    ///      "examples": [
    ///        "2019-08-24T14:15:22Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraTarget {
        ///Date and time at which the target was created
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///A non-unique field that refers to a target
        pub hostname: ::std::string::String,
        pub id: InfraTargetId,
        pub ip: InfraIpInfo,
        ///Date and time at which the target was modified
        pub modified_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl InfraTarget {
        pub fn builder() -> crate::infra::builder::InfraTarget {
            Default::default()
        }
    }

    ///`InfraTargetArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/infra_Target"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct InfraTargetArray(pub ::std::vec::Vec<InfraTarget>);

    impl ::std::ops::Deref for InfraTargetArray {
        type Target = ::std::vec::Vec<InfraTarget>;
        fn deref(&self) -> &::std::vec::Vec<InfraTarget> {
            &self.0
        }
    }

    impl ::std::convert::From<InfraTargetArray> for ::std::vec::Vec<InfraTarget> {
        fn from(value: InfraTargetArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<InfraTarget>> for InfraTargetArray {
        fn from(value: ::std::vec::Vec<InfraTarget>) -> Self {
            Self(value)
        }
    }

    ///Target identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "target_id",
    ///  "description": "Target identifier",
    ///  "examples": [
    ///    "0191dce4-9ab4-7fce-b660-8e5dec5172da"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct InfraTargetId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for InfraTargetId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<InfraTargetId> for ::uuid::Uuid {
        fn from(value: InfraTargetId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for InfraTargetId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for InfraTargetId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for InfraTargetId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for InfraTargetId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for InfraTargetId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`InfraTargetsDeleteBatchBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "target_ids"
    ///  ],
    ///  "properties": {
    ///    "target_ids": {
    ///      "description": "List of target IDs to bulk delete",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/infra_TargetId"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraTargetsDeleteBatchBody {
        ///List of target IDs to bulk delete
        pub target_ids: ::std::vec::Vec<InfraTargetId>,
    }

    impl InfraTargetsDeleteBatchBody {
        pub fn builder() -> crate::infra::builder::InfraTargetsDeleteBatchBody {
            Default::default()
        }
    }

    ///`InfraTargetsDeleteBatchPostBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "target_ids"
    ///  ],
    ///  "properties": {
    ///    "target_ids": {
    ///      "description": "List of target IDs to bulk delete",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/infra_TargetId"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraTargetsDeleteBatchPostBody {
        ///List of target IDs to bulk delete
        pub target_ids: ::std::vec::Vec<InfraTargetId>,
    }

    impl InfraTargetsDeleteBatchPostBody {
        pub fn builder() -> crate::infra::builder::InfraTargetsDeleteBatchPostBody {
            Default::default()
        }
    }

    ///`InfraTargetsPostBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "hostname",
    ///    "ip"
    ///  ],
    ///  "properties": {
    ///    "hostname": {
    ///      "description": "A non-unique field that refers to a target. Case
    /// insensitive, maximum\nlength of 255 characters, supports the use of
    /// special characters dash\nand period, does not support spaces, and must
    /// start and end with an\nalphanumeric character.",
    ///      "examples": [
    ///        "infra-access-target"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "ip": {
    ///      "$ref": "#/components/schemas/infra_IPInfo"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraTargetsPostBody {
        ///A non-unique field that refers to a target. Case insensitive,
        /// maximum length of 255 characters, supports the use of
        /// special characters dash and period, does not support spaces,
        /// and must start and end with an alphanumeric character.
        pub hostname: ::std::string::String,
        pub ip: InfraIpInfo,
    }

    impl InfraTargetsPostBody {
        pub fn builder() -> crate::infra::builder::InfraTargetsPostBody {
            Default::default()
        }
    }

    ///`InfraTargetsPutBatchBodyItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "hostname",
    ///    "ip"
    ///  ],
    ///  "properties": {
    ///    "hostname": {
    ///      "description": "A non-unique field that refers to a target. Case
    /// insensitive, maximum\nlength of 255 characters, supports the use of
    /// special characters dash\nand period, does not support spaces, and must
    /// start and end with an\nalphanumeric character.",
    ///      "examples": [
    ///        "infra-access-target"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "ip": {
    ///      "$ref": "#/components/schemas/infra_IPInfo"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraTargetsPutBatchBodyItem {
        ///A non-unique field that refers to a target. Case insensitive,
        /// maximum length of 255 characters, supports the use of
        /// special characters dash and period, does not support spaces,
        /// and must start and end with an alphanumeric character.
        pub hostname: ::std::string::String,
        pub ip: InfraIpInfo,
    }

    impl InfraTargetsPutBatchBodyItem {
        pub fn builder() -> crate::infra::builder::InfraTargetsPutBatchBodyItem {
            Default::default()
        }
    }

    ///`InfraTargetsPutBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "hostname",
    ///    "ip"
    ///  ],
    ///  "properties": {
    ///    "hostname": {
    ///      "description": "A non-unique field that refers to a target. Case
    /// insensitive, maximum\nlength of 255 characters, supports the use of
    /// special characters dash\nand period, does not support spaces, and must
    /// start and end with an\nalphanumeric character.",
    ///      "examples": [
    ///        "infra-access-target"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "ip": {
    ///      "$ref": "#/components/schemas/infra_IPInfo"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfraTargetsPutBody {
        ///A non-unique field that refers to a target. Case insensitive,
        /// maximum length of 255 characters, supports the use of
        /// special characters dash and period, does not support spaces,
        /// and must start and end with an alphanumeric character.
        pub hostname: ::std::string::String,
        pub ip: InfraIpInfo,
    }

    impl InfraTargetsPutBody {
        pub fn builder() -> crate::infra::builder::InfraTargetsPutBody {
            Default::default()
        }
    }

    ///`InfrastructureApplication`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Infrastructure application",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/access_infra_props"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/access_infra_app_req_embedded_policies"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InfrastructureApplication {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<AccessAppsComponentsSchemasName>,
        ///The policies that Access applies to the application.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub policies: ::std::vec::Vec<AccessInfraPolicyReq>,
        pub target_criteria: ::std::vec::Vec<AccessTargetCriteriaInfraApp>,
        #[serde(rename = "type")]
        pub type_: AccessType,
    }

    impl InfrastructureApplication {
        pub fn builder() -> crate::infra::builder::InfrastructureApplication {
            Default::default()
        }
    }
