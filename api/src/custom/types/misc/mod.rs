use crate::custom::types::*;

    ///`CustomHostnameFallbackOriginForAZoneUpdateFallbackOriginForCustomHostnamesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "origin"
    ///  ],
    ///  "properties": {
    ///    "origin": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_origin"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomHostnameFallbackOriginForAZoneUpdateFallbackOriginForCustomHostnamesBody {
        pub origin: TlsCertificatesAndHostnamesOrigin,
    }

    impl CustomHostnameFallbackOriginForAZoneUpdateFallbackOriginForCustomHostnamesBody {
        pub fn builder(
        ) -> crate::custom::builder::CustomHostnameFallbackOriginForAZoneUpdateFallbackOriginForCustomHostnamesBody
        {
            Default::default()
        }
    }

    ///`CustomHostnameForAZoneCreateCustomHostnameBody`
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
    ///    "custom_metadata": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_custom_metadata"
    ///    },
    ///    "hostname": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_hostname_post"
    ///    },
    ///    "ssl": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_sslpost"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomHostnameForAZoneCreateCustomHostnameBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub custom_metadata: ::std::option::Option<TlsCertificatesAndHostnamesCustomMetadata>,
        pub hostname: TlsCertificatesAndHostnamesHostnamePost,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ssl: ::std::option::Option<TlsCertificatesAndHostnamesSslpost>,
    }

    impl CustomHostnameForAZoneCreateCustomHostnameBody {
        pub fn builder() -> crate::custom::builder::CustomHostnameForAZoneCreateCustomHostnameBody {
            Default::default()
        }
    }

    ///`CustomHostnameForAZoneEditCustomHostnameBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "custom_metadata": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_custom_metadata"
    ///    },
    ///    "custom_origin_server": {
    ///      "$ref":
    /// "#/components/schemas/
    /// tls-certificates-and-hostnames_custom_origin_server"
    ///    },
    ///    "custom_origin_sni": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_custom_origin_sni"
    ///    },
    ///    "ssl": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_sslpost"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomHostnameForAZoneEditCustomHostnameBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub custom_metadata: ::std::option::Option<TlsCertificatesAndHostnamesCustomMetadata>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub custom_origin_server:
            ::std::option::Option<TlsCertificatesAndHostnamesCustomOriginServer>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub custom_origin_sni: ::std::option::Option<TlsCertificatesAndHostnamesCustomOriginSni>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ssl: ::std::option::Option<TlsCertificatesAndHostnamesSslpost>,
    }

    impl ::std::default::Default for CustomHostnameForAZoneEditCustomHostnameBody {
        fn default() -> Self {
            Self {
                custom_metadata: Default::default(),
                custom_origin_server: Default::default(),
                custom_origin_sni: Default::default(),
                ssl: Default::default(),
            }
        }
    }

    impl CustomHostnameForAZoneEditCustomHostnameBody {
        pub fn builder() -> crate::custom::builder::CustomHostnameForAZoneEditCustomHostnameBody {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsApiResponseCommon`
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
    /// "#/components/schemas/custom-indicator-feeds_schemas-messages"
    ///    },
    ///    "messages": {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_schemas-messages"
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
    pub struct CustomIndicatorFeedsApiResponseCommon {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsApiResponseCommon {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsApiResponseCommon {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/custom-indicator-feeds_messages"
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
    ///          "$ref": "#/components/schemas/custom-indicator-feeds_messages"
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
    pub struct CustomIndicatorFeedsApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<CustomIndicatorFeedsApiResponseCommonFailureErrorsItem>,
        pub messages: CustomIndicatorFeedsMessages,
        pub result: (),
        ///Whether the API call was successful
        pub success: bool,
    }

    impl CustomIndicatorFeedsApiResponseCommonFailure {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsApiResponseCommonFailureErrorsItem`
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
    pub struct CustomIndicatorFeedsApiResponseCommonFailureErrorsItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl CustomIndicatorFeedsApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomIndicatorFeedsApiResponseSingle(pub CustomIndicatorFeedsApiResponseCommon);

    impl ::std::ops::Deref for CustomIndicatorFeedsApiResponseSingle {
        type Target = CustomIndicatorFeedsApiResponseCommon;
        fn deref(&self) -> &CustomIndicatorFeedsApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsApiResponseSingle>
        for CustomIndicatorFeedsApiResponseCommon
    {
        fn from(value: CustomIndicatorFeedsApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsApiResponseCommon>
        for CustomIndicatorFeedsApiResponseSingle
    {
        fn from(value: CustomIndicatorFeedsApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`CustomIndicatorFeedsCreateFeed`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "description": "example feed description",
    ///      "name": "example_feed_1"
    ///    }
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_description"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsCreateFeed {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<CustomIndicatorFeedsDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CustomIndicatorFeedsName>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsCreateFeed {
        fn default() -> Self {
            Self {
                description: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsCreateFeed {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsCreateFeed {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsCreateFeedResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/custom-indicator-feeds_indicator_feed_item"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsCreateFeedResponse {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CustomIndicatorFeedsIndicatorFeedItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsCreateFeedResponse {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsCreateFeedResponse {
            Default::default()
        }
    }

    ///Indicator feed ID
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicator feed ID",
    ///  "examples": [
    ///    12
    ///  ],
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomIndicatorFeedsFeedId(pub i64);

    impl ::std::ops::Deref for CustomIndicatorFeedsFeedId {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsFeedId> for i64 {
        fn from(value: CustomIndicatorFeedsFeedId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for CustomIndicatorFeedsFeedId {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CustomIndicatorFeedsFeedId {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomIndicatorFeedsFeedId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CustomIndicatorFeedsFeedId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CustomIndicatorFeedsFeedId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The unique identifier for the indicator feed
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier for the indicator feed",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomIndicatorFeedsId(pub i64);

    impl ::std::ops::Deref for CustomIndicatorFeedsId {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsId> for i64 {
        fn from(value: CustomIndicatorFeedsId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for CustomIndicatorFeedsId {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CustomIndicatorFeedsId {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomIndicatorFeedsId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CustomIndicatorFeedsId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CustomIndicatorFeedsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier",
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
    pub struct CustomIndicatorFeedsIdentifier(::std::string::String);

    impl ::std::ops::Deref for CustomIndicatorFeedsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsIdentifier> for ::std::string::String {
        fn from(value: CustomIndicatorFeedsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CustomIndicatorFeedsIdentifier {
        type Err = crate::custom::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomIndicatorFeedsIdentifier {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CustomIndicatorFeedsIdentifier {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CustomIndicatorFeedsIdentifier {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CustomIndicatorFeedsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::custom::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CustomIndicatorFeedsIndicatorFeedItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "created_on": "2023-05-12T12:21:56.777653Z",
    ///      "description": "example feed description",
    ///      "id": 1,
    ///      "is_attributable": false,
    ///      "is_downloadable": false,
    ///      "is_public": false,
    ///      "modified_on": "2023-06-18T03:13:34.123321Z",
    ///      "name": "example_feed_1"
    ///    }
    ///  ],
    ///  "properties": {
    ///    "created_on": {
    ///      "description": "The date and time when the data entry was created",
    ///      "type": "string",
    ///      "format": "date-time",
    ///      "x-auditable": true
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_description"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_id"
    ///    },
    ///    "is_attributable": {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_is_attributable"
    ///    },
    ///    "is_downloadable": {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_is_downloadable"
    ///    },
    ///    "is_public": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_is_public"
    ///    },
    ///    "modified_on": {
    ///      "description": "The date and time when the data entry was last
    /// modified",
    ///      "type": "string",
    ///      "format": "date-time",
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsIndicatorFeedItem {
        ///The date and time when the data entry was created
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<CustomIndicatorFeedsDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<CustomIndicatorFeedsId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_attributable: ::std::option::Option<CustomIndicatorFeedsIsAttributable>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_downloadable: ::std::option::Option<CustomIndicatorFeedsIsDownloadable>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_public: ::std::option::Option<CustomIndicatorFeedsIsPublic>,
        ///The date and time when the data entry was last modified
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CustomIndicatorFeedsName>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsIndicatorFeedItem {
        fn default() -> Self {
            Self {
                created_on: Default::default(),
                description: Default::default(),
                id: Default::default(),
                is_attributable: Default::default(),
                is_downloadable: Default::default(),
                is_public: Default::default(),
                modified_on: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsIndicatorFeedItem {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsIndicatorFeedItem {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsIndicatorFeedMetadata`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "created_on": "2023-05-12T12:21:56.777653Z",
    ///      "description": "example feed description",
    ///      "id": 1,
    ///      "is_attributable": false,
    ///      "is_downloadable": false,
    ///      "is_public": false,
    ///      "latest_upload_status": "Complete",
    ///      "modified_on": "2023-06-18T03:13:34.123321Z",
    ///      "name": "example_feed_1"
    ///    }
    ///  ],
    ///  "properties": {
    ///    "created_on": {
    ///      "description": "The date and time when the data entry was created",
    ///      "type": "string",
    ///      "format": "date-time",
    ///      "x-auditable": true
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_description"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_id"
    ///    },
    ///    "is_attributable": {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_is_attributable"
    ///    },
    ///    "is_downloadable": {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_is_downloadable"
    ///    },
    ///    "is_public": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_is_public"
    ///    },
    ///    "latest_upload_status": {
    ///      "description": "Status of the latest snapshot uploaded",
    ///      "type": "string",
    ///      "enum": [
    ///        "Mirroring",
    ///        "Unifying",
    ///        "Loading",
    ///        "Provisioning",
    ///        "Complete",
    ///        "Error"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "modified_on": {
    ///      "description": "The date and time when the data entry was last
    /// modified",
    ///      "type": "string",
    ///      "format": "date-time",
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_name"
    ///    },
    ///    "provider_id": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_provider_id"
    ///    },
    ///    "provider_name": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_provider_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsIndicatorFeedMetadata {
        ///The date and time when the data entry was created
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<CustomIndicatorFeedsDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<CustomIndicatorFeedsId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_attributable: ::std::option::Option<CustomIndicatorFeedsIsAttributable>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_downloadable: ::std::option::Option<CustomIndicatorFeedsIsDownloadable>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_public: ::std::option::Option<CustomIndicatorFeedsIsPublic>,
        ///Status of the latest snapshot uploaded
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub latest_upload_status:
            ::std::option::Option<CustomIndicatorFeedsIndicatorFeedMetadataLatestUploadStatus>,
        ///The date and time when the data entry was last modified
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CustomIndicatorFeedsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub provider_id: ::std::option::Option<CustomIndicatorFeedsProviderId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub provider_name: ::std::option::Option<CustomIndicatorFeedsProviderName>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsIndicatorFeedMetadata {
        fn default() -> Self {
            Self {
                created_on: Default::default(),
                description: Default::default(),
                id: Default::default(),
                is_attributable: Default::default(),
                is_downloadable: Default::default(),
                is_public: Default::default(),
                latest_upload_status: Default::default(),
                modified_on: Default::default(),
                name: Default::default(),
                provider_id: Default::default(),
                provider_name: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsIndicatorFeedMetadata {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsIndicatorFeedMetadata {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsIndicatorFeedMetadataResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/custom-indicator-feeds_indicator_feed_metadata"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsIndicatorFeedMetadataResponse {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CustomIndicatorFeedsIndicatorFeedMetadata>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsIndicatorFeedMetadataResponse {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsIndicatorFeedMetadataResponse {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsIndicatorFeedResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "examples": [
    ///            [
    ///              {
    ///                "created_on": "2023-05-12T12:21:56.777653Z",
    ///                "description": "user specified description 1",
    ///                "id": 1,
    ///                "modified_on": "2023-06-18T03:13:34.123321Z",
    ///                "name": "user_specified_name_1"
    ///              },
    ///              {
    ///                "created_on": "2023-05-21T21:43:52.867525Z",
    ///                "description": "User specified description 2",
    ///                "id": 2,
    ///                "modified_on": "2023-06-28T18:46:18.764425Z",
    ///                "name": "user_specified_name_2"
    ///              }
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "$ref":
    /// "#/components/schemas/custom-indicator-feeds_indicator_feed_item"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsIndicatorFeedResponse {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<CustomIndicatorFeedsIndicatorFeedItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsIndicatorFeedResponse {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsIndicatorFeedResponse {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsIndicatorFeedResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/custom-indicator-feeds_indicator_feed_item"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsIndicatorFeedResponseSingle {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CustomIndicatorFeedsIndicatorFeedItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsIndicatorFeedResponseSingle {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsIndicatorFeedResponseSingle {
            Default::default()
        }
    }

    ///Whether the indicator feed can be attributed to a provider
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the indicator feed can be attributed to a
    /// provider",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomIndicatorFeedsIsAttributable(pub bool);

    impl ::std::ops::Deref for CustomIndicatorFeedsIsAttributable {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsIsAttributable> for bool {
        fn from(value: CustomIndicatorFeedsIsAttributable) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for CustomIndicatorFeedsIsAttributable {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CustomIndicatorFeedsIsAttributable {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomIndicatorFeedsIsAttributable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CustomIndicatorFeedsIsAttributable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CustomIndicatorFeedsIsAttributable {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether the indicator feed can be downloaded
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the indicator feed can be downloaded",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomIndicatorFeedsIsDownloadable(pub bool);

    impl ::std::ops::Deref for CustomIndicatorFeedsIsDownloadable {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsIsDownloadable> for bool {
        fn from(value: CustomIndicatorFeedsIsDownloadable) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for CustomIndicatorFeedsIsDownloadable {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CustomIndicatorFeedsIsDownloadable {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomIndicatorFeedsIsDownloadable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CustomIndicatorFeedsIsDownloadable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CustomIndicatorFeedsIsDownloadable {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether the indicator feed is exposed to customers
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the indicator feed is exposed to customers",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomIndicatorFeedsIsPublic(pub bool);

    impl ::std::ops::Deref for CustomIndicatorFeedsIsPublic {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsIsPublic> for bool {
        fn from(value: CustomIndicatorFeedsIsPublic) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for CustomIndicatorFeedsIsPublic {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CustomIndicatorFeedsIsPublic {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomIndicatorFeedsIsPublic {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CustomIndicatorFeedsIsPublic {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CustomIndicatorFeedsIsPublic {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`CustomIndicatorFeedsMessages`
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
    pub struct CustomIndicatorFeedsMessages(pub ::std::vec::Vec<CustomIndicatorFeedsMessagesItem>);

    impl ::std::ops::Deref for CustomIndicatorFeedsMessages {
        type Target = ::std::vec::Vec<CustomIndicatorFeedsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CustomIndicatorFeedsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsMessages>
        for ::std::vec::Vec<CustomIndicatorFeedsMessagesItem>
    {
        fn from(value: CustomIndicatorFeedsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CustomIndicatorFeedsMessagesItem>>
        for CustomIndicatorFeedsMessages
    {
        fn from(value: ::std::vec::Vec<CustomIndicatorFeedsMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CustomIndicatorFeedsMessagesItem`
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
    pub struct CustomIndicatorFeedsMessagesItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl CustomIndicatorFeedsMessagesItem {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsMessagesItem {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsPermissionListItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "description": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_description"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_id"
    ///    },
    ///    "is_attributable": {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_is_attributable"
    ///    },
    ///    "is_downloadable": {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_is_downloadable"
    ///    },
    ///    "is_public": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_is_public"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/custom-indicator-feeds_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsPermissionListItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<CustomIndicatorFeedsDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<CustomIndicatorFeedsId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_attributable: ::std::option::Option<CustomIndicatorFeedsIsAttributable>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_downloadable: ::std::option::Option<CustomIndicatorFeedsIsDownloadable>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_public: ::std::option::Option<CustomIndicatorFeedsIsPublic>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CustomIndicatorFeedsName>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsPermissionListItem {
        fn default() -> Self {
            Self {
                description: Default::default(),
                id: Default::default(),
                is_attributable: Default::default(),
                is_downloadable: Default::default(),
                is_public: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsPermissionListItem {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsPermissionListItem {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsPermissionListItemResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "examples": [
    ///            [
    ///              {
    ///                "description": "An important indicator list",
    ///                "id": 1,
    ///                "is_attributable": false,
    ///                "is_downloadable": false,
    ///                "is_public": false,
    ///                "name": "indicator_list_1"
    ///              },
    ///              {
    ///                "description": "An even more important indicator list",
    ///                "id": 2,
    ///                "is_attributable": true,
    ///                "is_downloadable": false,
    ///                "is_public": true,
    ///                "name": "indicator_list_2"
    ///              }
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "$ref":
    /// "#/components/schemas/custom-indicator-feeds_permission_list_item"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsPermissionListItemResponse {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<CustomIndicatorFeedsPermissionListItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsPermissionListItemResponse {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsPermissionListItemResponse {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsPermissionsRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "account_tag": {
    ///      "description": "The Cloudflare account tag of the account to change
    /// permissions on",
    ///      "examples": [
    ///        "823f45f16fd2f7e21e1e054aga4d2859"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "feed_id": {
    ///      "description": "The ID of the feed to add/remove permissions on",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsPermissionsRequest {
        ///The Cloudflare account tag of the account to change permissions on
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub account_tag: ::std::option::Option<::std::string::String>,
        ///The ID of the feed to add/remove permissions on
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub feed_id: ::std::option::Option<i64>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsPermissionsRequest {
        fn default() -> Self {
            Self {
                account_tag: Default::default(),
                feed_id: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsPermissionsRequest {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsPermissionsRequest {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsPermissionsResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/custom-indicator-feeds_permissions_update"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsPermissionsResponse {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CustomIndicatorFeedsPermissionsUpdate>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsPermissionsResponse {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsPermissionsResponse {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsPermissionsUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "success": {
    ///      "description": "Whether the update succeeded or not",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsPermissionsUpdate {
        ///Whether the update succeeded or not
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub success: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsPermissionsUpdate {
        fn default() -> Self {
            Self {
                success: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsPermissionsUpdate {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsPermissionsUpdate {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsSchemasMessages`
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
    pub struct CustomIndicatorFeedsSchemasMessages(
        pub ::std::vec::Vec<CustomIndicatorFeedsSchemasMessagesItem>,
    );

    impl ::std::ops::Deref for CustomIndicatorFeedsSchemasMessages {
        type Target = ::std::vec::Vec<CustomIndicatorFeedsSchemasMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CustomIndicatorFeedsSchemasMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CustomIndicatorFeedsSchemasMessages>
        for ::std::vec::Vec<CustomIndicatorFeedsSchemasMessagesItem>
    {
        fn from(value: CustomIndicatorFeedsSchemasMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CustomIndicatorFeedsSchemasMessagesItem>>
        for CustomIndicatorFeedsSchemasMessages
    {
        fn from(value: ::std::vec::Vec<CustomIndicatorFeedsSchemasMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CustomIndicatorFeedsSchemasMessagesItem`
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
    pub struct CustomIndicatorFeedsSchemasMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CustomIndicatorFeedsSchemasMessagesItemSource>,
    }

    impl CustomIndicatorFeedsSchemasMessagesItem {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsSchemasMessagesItem {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsSchemasMessagesItemSource`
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
    pub struct CustomIndicatorFeedsSchemasMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsSchemasMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsSchemasMessagesItemSource {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsSchemasMessagesItemSource {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsUpdateFeed`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "file_id": {
    ///      "description": "Feed id",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "filename": {
    ///      "description": "Name of the file unified in our system",
    ///      "examples": [
    ///        "snapshot_file.unified"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "status": {
    ///      "description": "Current status of upload, should be unified",
    ///      "examples": [
    ///        "unified"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsUpdateFeed {
        ///Feed id
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub file_id: ::std::option::Option<i64>,
        ///Name of the file unified in our system
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filename: ::std::option::Option<::std::string::String>,
        ///Current status of upload, should be unified
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsUpdateFeed {
        fn default() -> Self {
            Self {
                file_id: Default::default(),
                filename: Default::default(),
                status: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsUpdateFeed {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsUpdateFeed {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsUpdateFeedResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/custom-indicator-feeds_update_feed"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsUpdateFeedResponse {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CustomIndicatorFeedsUpdateFeed>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsUpdateFeedResponse {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsUpdateFeedResponse {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsUpdateIndicatorFeedDataBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "source": {
    ///      "description": "The file to upload",
    ///      "examples": [
    ///        "@/Users/me/test.stix2"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsUpdateIndicatorFeedDataBody {
        ///The file to upload
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsUpdateIndicatorFeedDataBody {
        fn default() -> Self {
            Self {
                source: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsUpdateIndicatorFeedDataBody {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsUpdateIndicatorFeedDataBody {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsUpdatePublicFieldRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "description": {
    ///      "description": "The new description of the feed",
    ///      "examples": [
    ///        "This is an example description"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "is_attributable": {
    ///      "description": "The new is_attributable value of the feed",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_downloadable": {
    ///      "description": "The new is_downloadable value of the feed",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_public": {
    ///      "description": "The new is_public value of the feed",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "description": "The new name of the feed",
    ///      "examples": [
    ///        "indicator_list"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsUpdatePublicFieldRequest {
        ///The new description of the feed
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///The new is_attributable value of the feed
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_attributable: ::std::option::Option<bool>,
        ///The new is_downloadable value of the feed
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_downloadable: ::std::option::Option<bool>,
        ///The new is_public value of the feed
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_public: ::std::option::Option<bool>,
        ///The new name of the feed
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CustomIndicatorFeedsUpdatePublicFieldRequest {
        fn default() -> Self {
            Self {
                description: Default::default(),
                is_attributable: Default::default(),
                is_downloadable: Default::default(),
                is_public: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl CustomIndicatorFeedsUpdatePublicFieldRequest {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsUpdatePublicFieldRequest {
            Default::default()
        }
    }

    ///`CustomIndicatorFeedsUpdatePublicFieldResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/custom-indicator-feeds_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/custom-indicator-feeds_indicator_feed_item"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomIndicatorFeedsUpdatePublicFieldResponse {
        pub errors: CustomIndicatorFeedsSchemasMessages,
        pub messages: CustomIndicatorFeedsSchemasMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CustomIndicatorFeedsIndicatorFeedItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomIndicatorFeedsUpdatePublicFieldResponse {
        pub fn builder() -> crate::custom::builder::CustomIndicatorFeedsUpdatePublicFieldResponse {
            Default::default()
        }
    }

    ///`CustomPagesApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/custom-pages_api-response-common"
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
    pub struct CustomPagesApiResponseCollection {
        pub errors: CustomPagesMessages,
        pub messages: CustomPagesMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<CustomPagesApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomPagesApiResponseCollection {
        pub fn builder() -> crate::custom::builder::CustomPagesApiResponseCollection {
            Default::default()
        }
    }

    ///`CustomPagesApiResponseCollectionResultInfo`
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
    pub struct CustomPagesApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for CustomPagesApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl CustomPagesApiResponseCollectionResultInfo {
        pub fn builder() -> crate::custom::builder::CustomPagesApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`CustomPagesApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/custom-pages_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/custom-pages_messages"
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
    pub struct CustomPagesApiResponseCommon {
        pub errors: CustomPagesMessages,
        pub messages: CustomPagesMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomPagesApiResponseCommon {
        pub fn builder() -> crate::custom::builder::CustomPagesApiResponseCommon {
            Default::default()
        }
    }

    ///`CustomPagesApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/custom-pages_messages"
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
    ///          "$ref": "#/components/schemas/custom-pages_messages"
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
    pub struct CustomPagesApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<CustomPagesApiResponseCommonFailureErrorsItem>,
        pub messages: CustomPagesMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomPagesApiResponseCommonFailure {
        pub fn builder() -> crate::custom::builder::CustomPagesApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`CustomPagesApiResponseCommonFailureErrorsItem`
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
    pub struct CustomPagesApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CustomPagesApiResponseCommonFailureErrorsItemSource>,
    }

    impl CustomPagesApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::custom::builder::CustomPagesApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`CustomPagesApiResponseCommonFailureErrorsItemSource`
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
    pub struct CustomPagesApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CustomPagesApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CustomPagesApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::custom::builder::CustomPagesApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`CustomPagesApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/custom-pages_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomPagesApiResponseSingle(pub CustomPagesApiResponseCommon);

    impl ::std::ops::Deref for CustomPagesApiResponseSingle {
        type Target = CustomPagesApiResponseCommon;
        fn deref(&self) -> &CustomPagesApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<CustomPagesApiResponseSingle> for CustomPagesApiResponseCommon {
        fn from(value: CustomPagesApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<CustomPagesApiResponseCommon> for CustomPagesApiResponseSingle {
        fn from(value: CustomPagesApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`CustomPagesCustomPage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/custom-pages_timestamp"
    ///    },
    ///    "description": {
    ///      "examples": [
    ///        "Basic Challenge"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "id": {
    ///      "examples": [
    ///        "basic_challenge"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/custom-pages_timestamp"
    ///    },
    ///    "preview_target": {
    ///      "examples": [
    ///        "block:basic-sec-captcha"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "required_tokens": {
    ///      "examples": [
    ///        [
    ///          "::CAPTCHA_BOX::"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "state": {
    ///      "$ref": "#/components/schemas/custom-pages_state"
    ///    },
    ///    "url": {
    ///      "$ref": "#/components/schemas/custom-pages_url"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomPagesCustomPage {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<CustomPagesTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<CustomPagesTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preview_target: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub required_tokens: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub state: ::std::option::Option<CustomPagesState>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub url: ::std::option::Option<CustomPagesUrl>,
    }

    impl ::std::default::Default for CustomPagesCustomPage {
        fn default() -> Self {
            Self {
                created_on: Default::default(),
                description: Default::default(),
                id: Default::default(),
                modified_on: Default::default(),
                preview_target: Default::default(),
                required_tokens: Default::default(),
                state: Default::default(),
                url: Default::default(),
            }
        }
    }

    impl CustomPagesCustomPage {
        pub fn builder() -> crate::custom::builder::CustomPagesCustomPage {
            Default::default()
        }
    }

    ///`CustomPagesCustomPageResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/custom-pages_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/custom-pages_custom_page"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomPagesCustomPageResult {
        pub errors: CustomPagesMessages,
        pub messages: CustomPagesMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CustomPagesCustomPage>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomPagesCustomPageResult {
        pub fn builder() -> crate::custom::builder::CustomPagesCustomPageResult {
            Default::default()
        }
    }

    ///`CustomPagesCustomPageResultList`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/custom-pages_api-response-collection"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/custom-pages_custom_page"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomPagesCustomPageResultList {
        pub errors: CustomPagesMessages,
        pub messages: CustomPagesMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<CustomPagesCustomPage>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<CustomPagesCustomPageResultListResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CustomPagesCustomPageResultList {
        pub fn builder() -> crate::custom::builder::CustomPagesCustomPageResultList {
            Default::default()
        }
    }

    ///`CustomPagesCustomPageResultListResultInfo`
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
    pub struct CustomPagesCustomPageResultListResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for CustomPagesCustomPageResultListResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl CustomPagesCustomPageResultListResultInfo {
        pub fn builder() -> crate::custom::builder::CustomPagesCustomPageResultListResultInfo {
            Default::default()
        }
    }

    ///`CustomPagesForAZoneUpdateACustomPageBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "state",
    ///    "url"
    ///  ],
    ///  "properties": {
    ///    "state": {
    ///      "$ref": "#/components/schemas/custom-pages_state"
    ///    },
    ///    "url": {
    ///      "$ref": "#/components/schemas/custom-pages_url"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomPagesForAZoneUpdateACustomPageBody {
        pub state: CustomPagesState,
        pub url: CustomPagesUrl,
    }

    impl CustomPagesForAZoneUpdateACustomPageBody {
        pub fn builder() -> crate::custom::builder::CustomPagesForAZoneUpdateACustomPageBody {
            Default::default()
        }
    }

    ///`CustomPagesForAnAccountUpdateACustomPageBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "state",
    ///    "url"
    ///  ],
    ///  "properties": {
    ///    "state": {
    ///      "$ref": "#/components/schemas/custom-pages_state"
    ///    },
    ///    "url": {
    ///      "$ref": "#/components/schemas/custom-pages_url"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomPagesForAnAccountUpdateACustomPageBody {
        pub state: CustomPagesState,
        pub url: CustomPagesUrl,
    }

    impl CustomPagesForAnAccountUpdateACustomPageBody {
        pub fn builder() -> crate::custom::builder::CustomPagesForAnAccountUpdateACustomPageBody {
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
    pub struct CustomPagesIdentifier(::std::string::String);

    impl ::std::ops::Deref for CustomPagesIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CustomPagesIdentifier> for ::std::string::String {
        fn from(value: CustomPagesIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CustomPagesIdentifier {
        type Err = crate::custom::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomPagesIdentifier {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CustomPagesIdentifier {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CustomPagesIdentifier {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CustomPagesIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::custom::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CustomPagesMessages`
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
    pub struct CustomPagesMessages(pub ::std::vec::Vec<CustomPagesMessagesItem>);

    impl ::std::ops::Deref for CustomPagesMessages {
        type Target = ::std::vec::Vec<CustomPagesMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CustomPagesMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CustomPagesMessages> for ::std::vec::Vec<CustomPagesMessagesItem> {
        fn from(value: CustomPagesMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CustomPagesMessagesItem>> for CustomPagesMessages {
        fn from(value: ::std::vec::Vec<CustomPagesMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CustomPagesMessagesItem`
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
    pub struct CustomPagesMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CustomPagesMessagesItemSource>,
    }

    impl CustomPagesMessagesItem {
        pub fn builder() -> crate::custom::builder::CustomPagesMessagesItem {
            Default::default()
        }
    }

    ///`CustomPagesMessagesItemSource`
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
    pub struct CustomPagesMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CustomPagesMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CustomPagesMessagesItemSource {
        pub fn builder() -> crate::custom::builder::CustomPagesMessagesItemSource {
            Default::default()
        }
    }

    ///`CustomPagesTimestamp`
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
    pub struct CustomPagesTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for CustomPagesTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<CustomPagesTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: CustomPagesTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for CustomPagesTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CustomPagesTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomPagesTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CustomPagesTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CustomPagesTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`CustomSslForAZoneEditSslConfigurationBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "bundle_method": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_bundle_method"
    ///    },
    ///    "certificate": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_certificate"
    ///    },
    ///    "deploy": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_deploy"
    ///    },
    ///    "geo_restrictions": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_geo_restrictions"
    ///    },
    ///    "policy": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_policy"
    ///    },
    ///    "private_key": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_private_key"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomSslForAZoneEditSslConfigurationBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bundle_method: ::std::option::Option<TlsCertificatesAndHostnamesBundleMethod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<TlsCertificatesAndHostnamesCertificate>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub deploy: ::std::option::Option<TlsCertificatesAndHostnamesDeploy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub geo_restrictions: ::std::option::Option<TlsCertificatesAndHostnamesGeoRestrictions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub policy: ::std::option::Option<TlsCertificatesAndHostnamesPolicy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub private_key: ::std::option::Option<TlsCertificatesAndHostnamesPrivateKey>,
    }

    impl ::std::default::Default for CustomSslForAZoneEditSslConfigurationBody {
        fn default() -> Self {
            Self {
                bundle_method: Default::default(),
                certificate: Default::default(),
                deploy: Default::default(),
                geo_restrictions: Default::default(),
                policy: Default::default(),
                private_key: Default::default(),
            }
        }
    }

    impl CustomSslForAZoneEditSslConfigurationBody {
        pub fn builder() -> crate::custom::builder::CustomSslForAZoneEditSslConfigurationBody {
            Default::default()
        }
    }

    ///`CustomSslForAZoneRePrioritizeSslCertificatesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "certificates"
    ///  ],
    ///  "properties": {
    ///    "certificates": {
    ///      "description": "Array of ordered certificates.",
    ///      "examples": [
    ///        [
    ///          {
    ///            "id": "5a7805061c76ada191ed06f989cc3dac",
    ///            "priority": 2
    ///          },
    ///          {
    ///            "id": "9a7806061c88ada191ed06f989cc3dac",
    ///            "priority": 1
    ///          }
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "properties": {
    ///          "id": {
    ///            "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_identifier"
    ///          },
    ///          "priority": {
    ///            "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_priority"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomSslForAZoneRePrioritizeSslCertificatesBody {
        ///Array of ordered certificates.
        pub certificates:
            ::std::vec::Vec<CustomSslForAZoneRePrioritizeSslCertificatesBodyCertificatesItem>,
    }

    impl CustomSslForAZoneRePrioritizeSslCertificatesBody {
        pub fn builder() -> crate::custom::builder::CustomSslForAZoneRePrioritizeSslCertificatesBody {
            Default::default()
        }
    }

    ///`CustomSslForAZoneRePrioritizeSslCertificatesBodyCertificatesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_identifier"
    ///    },
    ///    "priority": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_priority"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomSslForAZoneRePrioritizeSslCertificatesBodyCertificatesItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<TlsCertificatesAndHostnamesIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<TlsCertificatesAndHostnamesPriority>,
    }

    impl ::std::default::Default for CustomSslForAZoneRePrioritizeSslCertificatesBodyCertificatesItem {
        fn default() -> Self {
            Self {
                id: Default::default(),
                priority: Default::default(),
            }
        }
    }

    impl CustomSslForAZoneRePrioritizeSslCertificatesBodyCertificatesItem {
        pub fn builder() -> crate::custom::builder::CustomSslForAZoneRePrioritizeSslCertificatesBodyCertificatesItem
        {
            Default::default()
        }
    }
