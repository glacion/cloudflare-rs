use crate::email::types::*;

    ///`EmailAccountId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/email_identifier"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailAccountId(pub EmailIdentifier);

    impl ::std::ops::Deref for EmailAccountId {
        type Target = EmailIdentifier;
        fn deref(&self) -> &EmailIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<EmailAccountId> for EmailIdentifier {
        fn from(value: EmailAccountId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<EmailIdentifier> for EmailAccountId {
        fn from(value: EmailIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailAccountId {
        type Err = <EmailIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailAccountId {
        type Error = <EmailIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailAccountId {
        type Error = <EmailIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailAccountId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`EmailAddresses`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_destination_address_properties"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailAddresses(pub EmailDestinationAddressProperties);

    impl ::std::ops::Deref for EmailAddresses {
        type Target = EmailDestinationAddressProperties;
        fn deref(&self) -> &EmailDestinationAddressProperties {
            &self.0
        }
    }

    impl ::std::convert::From<EmailAddresses> for EmailDestinationAddressProperties {
        fn from(value: EmailAddresses) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<EmailDestinationAddressProperties> for EmailAddresses {
        fn from(value: EmailDestinationAddressProperties) -> Self {
            Self(value)
        }
    }

    ///`EmailApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-common"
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
    pub struct EmailApiResponseCollection {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<EmailApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailApiResponseCollection {
        pub fn builder() -> crate::email::builder::EmailApiResponseCollection {
            Default::default()
        }
    }

    ///`EmailApiResponseCollectionResultInfo`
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
    pub struct EmailApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for EmailApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl EmailApiResponseCollectionResultInfo {
        pub fn builder() -> crate::email::builder::EmailApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`EmailApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/email_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/email_messages"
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
    pub struct EmailApiResponseCommon {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailApiResponseCommon {
        pub fn builder() -> crate::email::builder::EmailApiResponseCommon {
            Default::default()
        }
    }

    ///`EmailApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailApiResponseSingle(pub EmailApiResponseCommon);

    impl ::std::ops::Deref for EmailApiResponseSingle {
        type Target = EmailApiResponseCommon;
        fn deref(&self) -> &EmailApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<EmailApiResponseSingle> for EmailApiResponseCommon {
        fn from(value: EmailApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<EmailApiResponseCommon> for EmailApiResponseSingle {
        fn from(value: EmailApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`EmailCatchAllRule`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "actions": {
    ///      "$ref": "#/components/schemas/email_rule_catchall-actions"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/email_rule_enabled"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/email_rule_identifier"
    ///    },
    ///    "matchers": {
    ///      "$ref": "#/components/schemas/email_rule_catchall-matchers"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/email_rule_name"
    ///    },
    ///    "tag": {
    ///      "$ref": "#/components/schemas/email_rule_tag"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailCatchAllRule {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub actions: ::std::option::Option<EmailRuleCatchallActions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<EmailRuleEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<EmailRuleIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matchers: ::std::option::Option<EmailRuleCatchallMatchers>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailRuleName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<EmailRuleTag>,
    }

    impl ::std::default::Default for EmailCatchAllRule {
        fn default() -> Self {
            Self {
                actions: Default::default(),
                enabled: Default::default(),
                id: Default::default(),
                matchers: Default::default(),
                name: Default::default(),
                tag: Default::default(),
            }
        }
    }

    impl EmailCatchAllRule {
        pub fn builder() -> crate::email::builder::EmailCatchAllRule {
            Default::default()
        }
    }

    ///`EmailCatchAllRuleResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/email_catch_all_rule"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailCatchAllRuleResponseSingle {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<EmailCatchAllRule>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailCatchAllRuleResponseSingle {
        pub fn builder() -> crate::email::builder::EmailCatchAllRuleResponseSingle {
            Default::default()
        }
    }

    ///`EmailCreateDestinationAddressProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "email"
    ///  ],
    ///  "properties": {
    ///    "email": {
    ///      "$ref": "#/components/schemas/email_email"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailCreateDestinationAddressProperties {
        pub email: EmailEmail,
    }

    impl EmailCreateDestinationAddressProperties {
        pub fn builder() -> crate::email::builder::EmailCreateDestinationAddressProperties {
            Default::default()
        }
    }

    ///The date and time the destination address has been created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The date and time the destination address has been
    /// created.",
    ///  "readOnly": true,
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
    pub struct EmailCreated(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for EmailCreated {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailCreated> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: EmailCreated) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for EmailCreated {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailCreated {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailCreated {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Destination address identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Destination address identifier.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "ea95132c15732412d22c1476fa83f27a"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailDestinationAddressIdentifier(::std::string::String);

    impl ::std::ops::Deref for EmailDestinationAddressIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailDestinationAddressIdentifier> for ::std::string::String {
        fn from(value: EmailDestinationAddressIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailDestinationAddressIdentifier {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailDestinationAddressIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailDestinationAddressIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailDestinationAddressIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailDestinationAddressIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailDestinationAddressProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created": {
    ///      "$ref": "#/components/schemas/email_created"
    ///    },
    ///    "email": {
    ///      "$ref": "#/components/schemas/email_email"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/email_destination_address_identifier"
    ///    },
    ///    "modified": {
    ///      "$ref": "#/components/schemas/email_modified"
    ///    },
    ///    "tag": {
    ///      "$ref": "#/components/schemas/email_destination_address_tag"
    ///    },
    ///    "verified": {
    ///      "$ref": "#/components/schemas/email_verified"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailDestinationAddressProperties {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<EmailCreated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<EmailEmail>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<EmailDestinationAddressIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified: ::std::option::Option<EmailModified>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<EmailDestinationAddressTag>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub verified: ::std::option::Option<EmailVerified>,
    }

    impl ::std::default::Default for EmailDestinationAddressProperties {
        fn default() -> Self {
            Self {
                created: Default::default(),
                email: Default::default(),
                id: Default::default(),
                modified: Default::default(),
                tag: Default::default(),
                verified: Default::default(),
            }
        }
    }

    impl EmailDestinationAddressProperties {
        pub fn builder() -> crate::email::builder::EmailDestinationAddressProperties {
            Default::default()
        }
    }

    ///`EmailDestinationAddressResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/email_addresses"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailDestinationAddressResponseSingle {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<EmailAddresses>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailDestinationAddressResponseSingle {
        pub fn builder() -> crate::email::builder::EmailDestinationAddressResponseSingle {
            Default::default()
        }
    }

    ///Destination address tag. (Deprecated, replaced by destination address
    /// identifier)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Destination address tag. (Deprecated, replaced by
    /// destination address identifier)",
    ///  "deprecated": true,
    ///  "readOnly": true,
    ///  "examples": [
    ///    "ea95132c15732412d22c1476fa83f27a"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailDestinationAddressTag(::std::string::String);

    impl ::std::ops::Deref for EmailDestinationAddressTag {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailDestinationAddressTag> for ::std::string::String {
        fn from(value: EmailDestinationAddressTag) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailDestinationAddressTag {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailDestinationAddressTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailDestinationAddressTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailDestinationAddressTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailDestinationAddressTag {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailDestinationAddressesResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-collection"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/email_addresses"
    ///          }
    ///        },
    ///        "result_info": {
    ///          "type": "object",
    ///          "properties": {
    ///            "count": {
    ///              "examples": [
    ///                1
    ///              ]
    ///            },
    ///            "page": {
    ///              "examples": [
    ///                1
    ///              ]
    ///            },
    ///            "per_page": {
    ///              "examples": [
    ///                20
    ///              ]
    ///            },
    ///            "total_count": {
    ///              "examples": [
    ///                1
    ///              ]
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
    pub struct EmailDestinationAddressesResponseCollection {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<EmailAddresses>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info:
            ::std::option::Option<EmailDestinationAddressesResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailDestinationAddressesResponseCollection {
        pub fn builder() -> crate::email::builder::EmailDestinationAddressesResponseCollection {
            Default::default()
        }
    }

    ///`EmailDestinationAddressesResponseCollectionResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "count": {
    ///      "type": "number"
    ///    },
    ///    "page": {
    ///      "type": "number"
    ///    },
    ///    "per_page": {
    ///      "type": "number"
    ///    },
    ///    "total_count": {
    ///      "type": "number"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailDestinationAddressesResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for EmailDestinationAddressesResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl EmailDestinationAddressesResponseCollectionResultInfo {
        pub fn builder() -> crate::email::builder::EmailDestinationAddressesResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///List of records needed to enable an Email Routing zone.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List of records needed to enable an Email Routing
    /// zone.",
    ///  "type": "object",
    ///  "properties": {
    ///    "content": {
    ///      "description": "DNS record content."
    ///    },
    ///    "name": {
    ///      "description": "DNS record name (or @ for the zone apex).",
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 255,
    ///      "x-auditable": true
    ///    },
    ///    "priority": {
    ///      "description": "Required for MX, SRV and URI records. Unused by
    /// other record types. Records with lower priorities are preferred.",
    ///      "examples": [
    ///        12
    ///      ],
    ///      "type": "number",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "ttl": {
    ///      "description": "Time to live, in seconds, of the DNS record. Must
    /// be between 60 and 86400, or 1 for 'automatic'.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number",
    ///      "anyOf": [
    ///        {
    ///          "examples": [
    ///            3600
    ///          ],
    ///          "type": "number",
    ///          "maximum": 86400.0,
    ///          "minimum": 1.0
    ///        },
    ///        {
    ///          "type": "number",
    ///          "enum": [
    ///            1.0
    ///          ]
    ///        }
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "DNS record type.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "NS"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "A",
    ///        "AAAA",
    ///        "CNAME",
    ///        "HTTPS",
    ///        "TXT",
    ///        "SRV",
    ///        "LOC",
    ///        "MX",
    ///        "NS",
    ///        "CERT",
    ///        "DNSKEY",
    ///        "DS",
    ///        "NAPTR",
    ///        "SMIMEA",
    ///        "SSHFP",
    ///        "SVCB",
    ///        "TLSA",
    ///        "URI"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailDnsRecord {
        ///DNS record content.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content: ::std::option::Option<::serde_json::Value>,
        ///DNS record name (or @ for the zone apex).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailDnsRecordName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<f64>,
        ///Time to live, in seconds, of the DNS record. Must be between 60 and
        /// 86400, or 1 for 'automatic'.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<EmailDnsRecordTtl>,
        ///DNS record type.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<EmailDnsRecordType>,
    }

    impl ::std::default::Default for EmailDnsRecord {
        fn default() -> Self {
            Self {
                content: Default::default(),
                name: Default::default(),
                priority: Default::default(),
                ttl: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl EmailDnsRecord {
        pub fn builder() -> crate::email::builder::EmailDnsRecord {
            Default::default()
        }
    }

    ///DNS record name (or @ for the zone apex).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "DNS record name (or @ for the zone apex).",
    ///  "examples": [
    ///    "example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 255,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailDnsRecordName(::std::string::String);

    impl ::std::ops::Deref for EmailDnsRecordName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailDnsRecordName> for ::std::string::String {
        fn from(value: EmailDnsRecordName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailDnsRecordName {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 255usize {
                return Err("longer than 255 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailDnsRecordName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailDnsRecordName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailDnsRecordName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailDnsRecordName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Time to live, in seconds, of the DNS record. Must be between 60 and
    /// 86400, or 1 for 'automatic'.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Time to live, in seconds, of the DNS record. Must be
    /// between 60 and 86400, or 1 for 'automatic'.",
    ///  "examples": [
    ///    1
    ///  ],
    ///  "type": "number",
    ///  "anyOf": [
    ///    {
    ///      "examples": [
    ///        3600
    ///      ],
    ///      "type": "number",
    ///      "maximum": 86400.0,
    ///      "minimum": 1.0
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
    pub struct EmailDnsRecordTtl {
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
        pub subtype_1: ::std::option::Option<EmailDnsRecordTtlSubtype1>,
    }

    impl ::std::default::Default for EmailDnsRecordTtl {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl EmailDnsRecordTtl {
        pub fn builder() -> crate::email::builder::EmailDnsRecordTtl {
            Default::default()
        }
    }

    ///`EmailDnsRecordTtlSubtype1`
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
    pub struct EmailDnsRecordTtlSubtype1(f64);

    impl ::std::ops::Deref for EmailDnsRecordTtlSubtype1 {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<EmailDnsRecordTtlSubtype1> for f64 {
        fn from(value: EmailDnsRecordTtlSubtype1) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<f64> for EmailDnsRecordTtlSubtype1 {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: f64) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if ![1.0_f64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailDnsRecordTtlSubtype1 {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<f64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///`EmailDnsSettingsResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-collection"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/email_dns_record"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailDnsSettingsResponseCollection {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<EmailDnsRecord>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<EmailDnsSettingsResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailDnsSettingsResponseCollection {
        pub fn builder() -> crate::email::builder::EmailDnsSettingsResponseCollection {
            Default::default()
        }
    }

    ///`EmailDnsSettingsResponseCollectionResultInfo`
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
    pub struct EmailDnsSettingsResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for EmailDnsSettingsResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl EmailDnsSettingsResponseCollectionResultInfo {
        pub fn builder() -> crate::email::builder::EmailDnsSettingsResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///The contact email address of the user.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The contact email address of the user.",
    ///  "examples": [
    ///    "user@example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 90,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailEmail(::std::string::String);

    impl ::std::ops::Deref for EmailEmail {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmail> for ::std::string::String {
        fn from(value: EmailEmail) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailEmail {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 90usize {
                return Err("longer than 90 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailEmail {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailEmail {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailEmail {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailEmail {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailEmailRoutingDnsQueryResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-collection"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "errors": {
    ///              "$ref":
    /// "#/components/schemas/email_email_routing_get_response_dns_errors"
    ///            },
    ///            "record": {
    ///              "type": "array",
    ///              "items": {
    ///                "$ref": "#/components/schemas/email_dns_record"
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
    pub struct EmailEmailRoutingDnsQueryResponse {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<EmailEmailRoutingDnsQueryResponseResult>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<EmailEmailRoutingDnsQueryResponseResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailEmailRoutingDnsQueryResponse {
        pub fn builder() -> crate::email::builder::EmailEmailRoutingDnsQueryResponse {
            Default::default()
        }
    }

    ///`EmailEmailRoutingDnsQueryResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "errors": {
    ///      "$ref":
    /// "#/components/schemas/email_email_routing_get_response_dns_errors"
    ///    },
    ///    "record": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email_dns_record"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailEmailRoutingDnsQueryResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub errors: ::std::option::Option<EmailEmailRoutingGetResponseDnsErrors>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub record: ::std::vec::Vec<EmailDnsRecord>,
    }

    impl ::std::default::Default for EmailEmailRoutingDnsQueryResponseResult {
        fn default() -> Self {
            Self {
                errors: Default::default(),
                record: Default::default(),
            }
        }
    }

    impl EmailEmailRoutingDnsQueryResponseResult {
        pub fn builder() -> crate::email::builder::EmailEmailRoutingDnsQueryResponseResult {
            Default::default()
        }
    }

    ///`EmailEmailRoutingDnsQueryResponseResultInfo`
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
    pub struct EmailEmailRoutingDnsQueryResponseResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for EmailEmailRoutingDnsQueryResponseResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl EmailEmailRoutingDnsQueryResponseResultInfo {
        pub fn builder() -> crate::email::builder::EmailEmailRoutingDnsQueryResponseResultInfo {
            Default::default()
        }
    }

    ///`EmailEmailRoutingGetResponseDnsError`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "code": {
    ///      "type": "string"
    ///    },
    ///    "missing": {
    ///      "$ref": "#/components/schemas/email_dns_record"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailEmailRoutingGetResponseDnsError {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub code: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub missing: ::std::option::Option<EmailDnsRecord>,
    }

    impl ::std::default::Default for EmailEmailRoutingGetResponseDnsError {
        fn default() -> Self {
            Self {
                code: Default::default(),
                missing: Default::default(),
            }
        }
    }

    impl EmailEmailRoutingGetResponseDnsError {
        pub fn builder() -> crate::email::builder::EmailEmailRoutingGetResponseDnsError {
            Default::default()
        }
    }

    ///`EmailEmailRoutingGetResponseDnsErrors`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref":
    /// "#/components/schemas/email_email_routing_get_response_dns_error"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailEmailRoutingGetResponseDnsErrors(
        pub ::std::vec::Vec<EmailEmailRoutingGetResponseDnsError>,
    );

    impl ::std::ops::Deref for EmailEmailRoutingGetResponseDnsErrors {
        type Target = ::std::vec::Vec<EmailEmailRoutingGetResponseDnsError>;
        fn deref(&self) -> &::std::vec::Vec<EmailEmailRoutingGetResponseDnsError> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmailRoutingGetResponseDnsErrors>
        for ::std::vec::Vec<EmailEmailRoutingGetResponseDnsError>
    {
        fn from(value: EmailEmailRoutingGetResponseDnsErrors) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<EmailEmailRoutingGetResponseDnsError>>
        for EmailEmailRoutingGetResponseDnsErrors
    {
        fn from(value: ::std::vec::Vec<EmailEmailRoutingGetResponseDnsError>) -> Self {
            Self(value)
        }
    }

    ///The date and time the settings have been created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The date and time the settings have been created.",
    ///  "readOnly": true,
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
    pub struct EmailEmailSettingCreated(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for EmailEmailSettingCreated {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmailSettingCreated> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: EmailEmailSettingCreated) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for EmailEmailSettingCreated {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailEmailSettingCreated {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailEmailSettingCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailEmailSettingCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailEmailSettingCreated {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    impl ::std::convert::From<::std::option::Option<EmailEmailSettingDnsRequestBodyInner>>
        for EmailEmailSettingDnsRequestBody
    {
        fn from(value: ::std::option::Option<EmailEmailSettingDnsRequestBodyInner>) -> Self {
            Self(value)
        }
    }

    ///`EmailEmailSettingDnsRequestBodyInner`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/email_email_setting_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailEmailSettingDnsRequestBodyInner {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailEmailSettingName>,
    }

    impl ::std::default::Default for EmailEmailSettingDnsRequestBodyInner {
        fn default() -> Self {
            Self {
                name: Default::default(),
            }
        }
    }

    impl EmailEmailSettingDnsRequestBodyInner {
        pub fn builder() -> crate::email::builder::EmailEmailSettingDnsRequestBodyInner {
            Default::default()
        }
    }

    ///State of the zone settings for Email Routing.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "State of the zone settings for Email Routing.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "enum": [
    ///    true,
    ///    false
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailEmailSettingEnabled(pub bool);

    impl ::std::ops::Deref for EmailEmailSettingEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmailSettingEnabled> for bool {
        fn from(value: EmailEmailSettingEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for EmailEmailSettingEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailEmailSettingEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailEmailSettingEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailEmailSettingEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailEmailSettingEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Email Routing settings identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Email Routing settings identifier.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "75610dab9e69410a82cf7e400a09ecec"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailEmailSettingIdentifier(::std::string::String);

    impl ::std::ops::Deref for EmailEmailSettingIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmailSettingIdentifier> for ::std::string::String {
        fn from(value: EmailEmailSettingIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailEmailSettingIdentifier {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailEmailSettingIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailEmailSettingIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailEmailSettingIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailEmailSettingIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The date and time the settings have been modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The date and time the settings have been modified.",
    ///  "readOnly": true,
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
    pub struct EmailEmailSettingModified(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for EmailEmailSettingModified {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmailSettingModified> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: EmailEmailSettingModified) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for EmailEmailSettingModified {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailEmailSettingModified {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailEmailSettingModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailEmailSettingModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailEmailSettingModified {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Flag to check if the user skipped the configuration wizard.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Flag to check if the user skipped the configuration
    /// wizard.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "enum": [
    ///    true,
    ///    false
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailEmailSettingSkipWizard(pub bool);

    impl ::std::ops::Deref for EmailEmailSettingSkipWizard {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmailSettingSkipWizard> for bool {
        fn from(value: EmailEmailSettingSkipWizard) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for EmailEmailSettingSkipWizard {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailEmailSettingSkipWizard {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailEmailSettingSkipWizard {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailEmailSettingSkipWizard {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailEmailSettingSkipWizard {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Email Routing settings tag. (Deprecated, replaced by Email Routing
    /// settings identifier)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Email Routing settings tag. (Deprecated, replaced by
    /// Email Routing settings identifier)",
    ///  "deprecated": true,
    ///  "readOnly": true,
    ///  "examples": [
    ///    "75610dab9e69410a82cf7e400a09ecec"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailEmailSettingTag(::std::string::String);

    impl ::std::ops::Deref for EmailEmailSettingTag {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailEmailSettingTag> for ::std::string::String {
        fn from(value: EmailEmailSettingTag) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailEmailSettingTag {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailEmailSettingTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailEmailSettingTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailEmailSettingTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailEmailSettingTag {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailEmailSettingsProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "id",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "created": {
    ///      "$ref": "#/components/schemas/email_email_setting_created"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/email_email_setting_enabled"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/email_email_setting_identifier"
    ///    },
    ///    "modified": {
    ///      "$ref": "#/components/schemas/email_email_setting_modified"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/email_email_setting_name"
    ///    },
    ///    "skip_wizard": {
    ///      "$ref": "#/components/schemas/email_email_setting_skip-wizard"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/email_email_setting_status"
    ///    },
    ///    "tag": {
    ///      "$ref": "#/components/schemas/email_email_setting_tag"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailEmailSettingsProperties {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<EmailEmailSettingCreated>,
        pub enabled: EmailEmailSettingEnabled,
        pub id: EmailEmailSettingIdentifier,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified: ::std::option::Option<EmailEmailSettingModified>,
        pub name: EmailEmailSettingName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub skip_wizard: ::std::option::Option<EmailEmailSettingSkipWizard>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<EmailEmailSettingStatus>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<EmailEmailSettingTag>,
    }

    impl EmailEmailSettingsProperties {
        pub fn builder() -> crate::email::builder::EmailEmailSettingsProperties {
            Default::default()
        }
    }

    ///`EmailEmailSettingsResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/email_settings"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailEmailSettingsResponseSingle {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<EmailSettings>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailEmailSettingsResponseSingle {
        pub fn builder() -> crate::email::builder::EmailEmailSettingsResponseSingle {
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
    pub struct EmailIdentifier(::std::string::String);

    impl ::std::ops::Deref for EmailIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailIdentifier> for ::std::string::String {
        fn from(value: EmailIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailIdentifier {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailMessages`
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
    pub struct EmailMessages(pub ::std::vec::Vec<EmailMessagesItem>);

    impl ::std::ops::Deref for EmailMessages {
        type Target = ::std::vec::Vec<EmailMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<EmailMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailMessages> for ::std::vec::Vec<EmailMessagesItem> {
        fn from(value: EmailMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<EmailMessagesItem>> for EmailMessages {
        fn from(value: ::std::vec::Vec<EmailMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`EmailMessagesItem`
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
    pub struct EmailMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<EmailMessagesItemSource>,
    }

    impl EmailMessagesItem {
        pub fn builder() -> crate::email::builder::EmailMessagesItem {
            Default::default()
        }
    }

    ///`EmailMessagesItemSource`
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
    pub struct EmailMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for EmailMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl EmailMessagesItemSource {
        pub fn builder() -> crate::email::builder::EmailMessagesItemSource {
            Default::default()
        }
    }

    ///The date and time the destination address was last modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The date and time the destination address was last
    /// modified.",
    ///  "readOnly": true,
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
    pub struct EmailModified(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for EmailModified {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailModified> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: EmailModified) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for EmailModified {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailModified {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailModified {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Actions pattern.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Actions pattern.",
    ///  "type": "object",
    ///  "required": [
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "type": {
    ///      "description": "Type of supported action.",
    ///      "examples": [
    ///        "forward"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "drop",
    ///        "forward",
    ///        "worker"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Value for action.",
    ///        "examples": [
    ///          "destinationaddress@example.net"
    ///        ],
    ///        "type": "string",
    ///        "maxLength": 90,
    ///        "x-auditable": true
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailRuleAction {
        ///Type of supported action.
        #[serde(rename = "type")]
        pub type_: EmailRuleActionType,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub value: ::std::vec::Vec<EmailRuleActionValueItem>,
    }

    impl EmailRuleAction {
        pub fn builder() -> crate::email::builder::EmailRuleAction {
            Default::default()
        }
    }

    ///Value for action.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value for action.",
    ///  "examples": [
    ///    "destinationaddress@example.net"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 90,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailRuleActionValueItem(::std::string::String);

    impl ::std::ops::Deref for EmailRuleActionValueItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleActionValueItem> for ::std::string::String {
        fn from(value: EmailRuleActionValueItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailRuleActionValueItem {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 90usize {
                return Err("longer than 90 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRuleActionValueItem {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailRuleActionValueItem {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailRuleActionValueItem {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailRuleActionValueItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///List actions patterns.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List actions patterns.",
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/email_rule_action"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailRuleActions(pub ::std::vec::Vec<EmailRuleAction>);

    impl ::std::ops::Deref for EmailRuleActions {
        type Target = ::std::vec::Vec<EmailRuleAction>;
        fn deref(&self) -> &::std::vec::Vec<EmailRuleAction> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleActions> for ::std::vec::Vec<EmailRuleAction> {
        fn from(value: EmailRuleActions) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<EmailRuleAction>> for EmailRuleActions {
        fn from(value: ::std::vec::Vec<EmailRuleAction>) -> Self {
            Self(value)
        }
    }

    ///Action for the catch-all routing rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Action for the catch-all routing rule.",
    ///  "type": "object",
    ///  "required": [
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "type": {
    ///      "description": "Type of action for catch-all rule.",
    ///      "examples": [
    ///        "forward"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "drop",
    ///        "forward",
    ///        "worker"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "description": "Input value for action.",
    ///        "examples": [
    ///          "destinationaddress@example.net"
    ///        ],
    ///        "type": "string",
    ///        "maxLength": 90,
    ///        "x-auditable": true
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailRuleCatchallAction {
        ///Type of action for catch-all rule.
        #[serde(rename = "type")]
        pub type_: EmailRuleCatchallActionType,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub value: ::std::vec::Vec<EmailRuleCatchallActionValueItem>,
    }

    impl EmailRuleCatchallAction {
        pub fn builder() -> crate::email::builder::EmailRuleCatchallAction {
            Default::default()
        }
    }

    ///Input value for action.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Input value for action.",
    ///  "examples": [
    ///    "destinationaddress@example.net"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 90,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailRuleCatchallActionValueItem(::std::string::String);

    impl ::std::ops::Deref for EmailRuleCatchallActionValueItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleCatchallActionValueItem> for ::std::string::String {
        fn from(value: EmailRuleCatchallActionValueItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailRuleCatchallActionValueItem {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 90usize {
                return Err("longer than 90 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRuleCatchallActionValueItem {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailRuleCatchallActionValueItem {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailRuleCatchallActionValueItem {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailRuleCatchallActionValueItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///List actions for the catch-all routing rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List actions for the catch-all routing rule.",
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/email_rule_catchall-action"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailRuleCatchallActions(pub ::std::vec::Vec<EmailRuleCatchallAction>);

    impl ::std::ops::Deref for EmailRuleCatchallActions {
        type Target = ::std::vec::Vec<EmailRuleCatchallAction>;
        fn deref(&self) -> &::std::vec::Vec<EmailRuleCatchallAction> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleCatchallActions> for ::std::vec::Vec<EmailRuleCatchallAction> {
        fn from(value: EmailRuleCatchallActions) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<EmailRuleCatchallAction>> for EmailRuleCatchallActions {
        fn from(value: ::std::vec::Vec<EmailRuleCatchallAction>) -> Self {
            Self(value)
        }
    }

    ///Matcher for catch-all routing rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Matcher for catch-all routing rule.",
    ///  "type": "object",
    ///  "required": [
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "type": {
    ///      "description": "Type of matcher. Default is 'all'.",
    ///      "examples": [
    ///        "all"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "all"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailRuleCatchallMatcher {
        ///Type of matcher. Default is 'all'.
        #[serde(rename = "type")]
        pub type_: EmailRuleCatchallMatcherType,
    }

    impl EmailRuleCatchallMatcher {
        pub fn builder() -> crate::email::builder::EmailRuleCatchallMatcher {
            Default::default()
        }
    }

    ///List of matchers for the catch-all routing rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List of matchers for the catch-all routing rule.",
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/email_rule_catchall-matcher"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailRuleCatchallMatchers(pub ::std::vec::Vec<EmailRuleCatchallMatcher>);

    impl ::std::ops::Deref for EmailRuleCatchallMatchers {
        type Target = ::std::vec::Vec<EmailRuleCatchallMatcher>;
        fn deref(&self) -> &::std::vec::Vec<EmailRuleCatchallMatcher> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleCatchallMatchers> for ::std::vec::Vec<EmailRuleCatchallMatcher> {
        fn from(value: EmailRuleCatchallMatchers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<EmailRuleCatchallMatcher>> for EmailRuleCatchallMatchers {
        fn from(value: ::std::vec::Vec<EmailRuleCatchallMatcher>) -> Self {
            Self(value)
        }
    }

    ///Routing rule status.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Routing rule status.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "enum": [
    ///    true,
    ///    false
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailRuleEnabled(pub bool);

    impl ::std::ops::Deref for EmailRuleEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleEnabled> for bool {
        fn from(value: EmailRuleEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for EmailRuleEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailRuleEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRuleEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailRuleEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailRuleEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Routing rule identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Routing rule identifier.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "a7e6fb77503c41d8a7f3113c6918f10c"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailRuleIdentifier(::std::string::String);

    impl ::std::ops::Deref for EmailRuleIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleIdentifier> for ::std::string::String {
        fn from(value: EmailRuleIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailRuleIdentifier {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRuleIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailRuleIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailRuleIdentifier {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailRuleIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Matching pattern to forward your actions.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Matching pattern to forward your actions.",
    ///  "type": "object",
    ///  "required": [
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "field": {
    ///      "description": "Field for type matcher.",
    ///      "examples": [
    ///        "to"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "to"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "Type of matcher.",
    ///      "examples": [
    ///        "literal"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "all",
    ///        "literal"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "description": "Value for matcher.",
    ///      "examples": [
    ///        "test@example.com"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 90,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailRuleMatcher {
        ///Field for type matcher.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub field: ::std::option::Option<EmailRuleMatcherField>,
        ///Type of matcher.
        #[serde(rename = "type")]
        pub type_: EmailRuleMatcherType,
        ///Value for matcher.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<EmailRuleMatcherValue>,
    }

    impl EmailRuleMatcher {
        pub fn builder() -> crate::email::builder::EmailRuleMatcher {
            Default::default()
        }
    }

    ///Value for matcher.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value for matcher.",
    ///  "examples": [
    ///    "test@example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 90,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailRuleMatcherValue(::std::string::String);

    impl ::std::ops::Deref for EmailRuleMatcherValue {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleMatcherValue> for ::std::string::String {
        fn from(value: EmailRuleMatcherValue) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailRuleMatcherValue {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 90usize {
                return Err("longer than 90 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRuleMatcherValue {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailRuleMatcherValue {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailRuleMatcherValue {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailRuleMatcherValue {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Matching patterns to forward to your actions.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Matching patterns to forward to your actions.",
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/email_rule_matcher"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailRuleMatchers(pub ::std::vec::Vec<EmailRuleMatcher>);

    impl ::std::ops::Deref for EmailRuleMatchers {
        type Target = ::std::vec::Vec<EmailRuleMatcher>;
        fn deref(&self) -> &::std::vec::Vec<EmailRuleMatcher> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleMatchers> for ::std::vec::Vec<EmailRuleMatcher> {
        fn from(value: EmailRuleMatchers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<EmailRuleMatcher>> for EmailRuleMatchers {
        fn from(value: ::std::vec::Vec<EmailRuleMatcher>) -> Self {
            Self(value)
        }
    }

    ///Routing rule name.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Routing rule name.",
    ///  "examples": [
    ///    "Send to user@example.net rule."
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 256,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailRuleName(::std::string::String);

    impl ::std::ops::Deref for EmailRuleName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleName> for ::std::string::String {
        fn from(value: EmailRuleName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailRuleName {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 256usize {
                return Err("longer than 256 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRuleName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailRuleName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailRuleName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailRuleName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailRulePriority`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Priority of the routing rule.",
    ///  "type": "number",
    ///  "minimum": 0.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailRulePriority(pub f64);

    impl ::std::ops::Deref for EmailRulePriority {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRulePriority> for f64 {
        fn from(value: EmailRulePriority) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for EmailRulePriority {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailRulePriority {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRulePriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailRulePriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailRulePriority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`EmailRuleProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "actions": {
    ///      "$ref": "#/components/schemas/email_rule_actions"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/email_rule_enabled"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/email_rule_identifier"
    ///    },
    ///    "matchers": {
    ///      "$ref": "#/components/schemas/email_rule_matchers"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/email_rule_name"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/email_rule_priority"
    ///    },
    ///    "tag": {
    ///      "$ref": "#/components/schemas/email_rule_tag"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailRuleProperties {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub actions: ::std::option::Option<EmailRuleActions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<EmailRuleEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<EmailRuleIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub matchers: ::std::option::Option<EmailRuleMatchers>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailRuleName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<EmailRulePriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tag: ::std::option::Option<EmailRuleTag>,
    }

    impl ::std::default::Default for EmailRuleProperties {
        fn default() -> Self {
            Self {
                actions: Default::default(),
                enabled: Default::default(),
                id: Default::default(),
                matchers: Default::default(),
                name: Default::default(),
                priority: Default::default(),
                tag: Default::default(),
            }
        }
    }

    impl EmailRuleProperties {
        pub fn builder() -> crate::email::builder::EmailRuleProperties {
            Default::default()
        }
    }

    ///`EmailRuleResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/email_rules"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailRuleResponseSingle {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<EmailRules>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailRuleResponseSingle {
        pub fn builder() -> crate::email::builder::EmailRuleResponseSingle {
            Default::default()
        }
    }

    ///Routing rule tag. (Deprecated, replaced by routing rule identifier)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Routing rule tag. (Deprecated, replaced by routing rule
    /// identifier)",
    ///  "deprecated": true,
    ///  "readOnly": true,
    ///  "examples": [
    ///    "a7e6fb77503c41d8a7f3113c6918f10c"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailRuleTag(::std::string::String);

    impl ::std::ops::Deref for EmailRuleTag {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRuleTag> for ::std::string::String {
        fn from(value: EmailRuleTag) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailRuleTag {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailRuleTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailRuleTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailRuleTag {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailRuleTag {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailRules`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_rule_properties"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailRules(pub EmailRuleProperties);

    impl ::std::ops::Deref for EmailRules {
        type Target = EmailRuleProperties;
        fn deref(&self) -> &EmailRuleProperties {
            &self.0
        }
    }

    impl ::std::convert::From<EmailRules> for EmailRuleProperties {
        fn from(value: EmailRules) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<EmailRuleProperties> for EmailRules {
        fn from(value: EmailRuleProperties) -> Self {
            Self(value)
        }
    }

    ///`EmailRulesResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_api-response-collection"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/email_rules"
    ///          }
    ///        },
    ///        "result_info": {
    ///          "type": "object",
    ///          "properties": {
    ///            "count": {
    ///              "examples": [
    ///                1
    ///              ]
    ///            },
    ///            "page": {
    ///              "examples": [
    ///                1
    ///              ]
    ///            },
    ///            "per_page": {
    ///              "examples": [
    ///                20
    ///              ]
    ///            },
    ///            "total_count": {
    ///              "examples": [
    ///                1
    ///              ]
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
    pub struct EmailRulesResponseCollection {
        pub errors: EmailMessages,
        pub messages: EmailMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<EmailRules>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<EmailRulesResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl EmailRulesResponseCollection {
        pub fn builder() -> crate::email::builder::EmailRulesResponseCollection {
            Default::default()
        }
    }

    ///`EmailRulesResponseCollectionResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "count": {
    ///      "type": "number"
    ///    },
    ///    "page": {
    ///      "type": "number"
    ///    },
    ///    "per_page": {
    ///      "type": "number"
    ///    },
    ///    "total_count": {
    ///      "type": "number"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailRulesResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for EmailRulesResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl EmailRulesResponseCollectionResultInfo {
        pub fn builder() -> crate::email::builder::EmailRulesResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///Account Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "account_id",
    ///  "description": "Account Identifier",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityAccountId(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityAccountId> for ::std::string::String {
        fn from(value: EmailSecurityAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityAccountId {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityAccountId {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityAccountId {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityAccountId {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The unique identifier for the allow policy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "identifier",
    ///  "description": "The unique identifier for the allow policy.",
    ///  "examples": [
    ///    2401
    ///  ],
    ///  "type": "integer",
    ///  "format": "int32"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailSecurityAllowPolicyId(pub i32);

    impl ::std::ops::Deref for EmailSecurityAllowPolicyId {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityAllowPolicyId> for i32 {
        fn from(value: EmailSecurityAllowPolicyId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i32> for EmailSecurityAllowPolicyId {
        fn from(value: i32) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailSecurityAllowPolicyId {
        type Err = <i32 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityAllowPolicyId {
        type Error = <i32 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailSecurityAllowPolicyId {
        type Error = <i32 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailSecurityAllowPolicyId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`EmailSecurityApiResponseCommon`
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
    ///      "examples": [
    ///        []
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_Message"
    ///      }
    ///    },
    ///    "messages": {
    ///      "examples": [
    ///        []
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_Message"
    ///      }
    ///    },
    ///    "success": {
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityApiResponseCommon {
        pub errors: ::std::vec::Vec<EmailSecurityMessage>,
        pub messages: ::std::vec::Vec<EmailSecurityMessage>,
        pub success: bool,
    }

    impl EmailSecurityApiResponseCommon {
        pub fn builder() -> crate::email::builder::EmailSecurityApiResponseCommon {
            Default::default()
        }
    }

    ///`EmailSecurityAttachment`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "size"
    ///  ],
    ///  "properties": {
    ///    "content_type": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "detection": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "encrypted": {
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ]
    ///    },
    ///    "name": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "size": {
    ///      "type": "integer",
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityAttachment {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content_type: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub detection: ::std::option::Option<EmailSecurityDispositionLabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub encrypted: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        pub size: u64,
    }

    impl EmailSecurityAttachment {
        pub fn builder() -> crate::email::builder::EmailSecurityAttachment {
            Default::default()
        }
    }

    ///`EmailSecurityBatchAllowPoliciesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "deletes",
    ///    "patches",
    ///    "posts",
    ///    "puts"
    ///  ],
    ///  "properties": {
    ///    "deletes": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "id"
    ///        ],
    ///        "properties": {
    ///          "id": {
    ///            "title": "identifier",
    ///            "description": "The unique identifier for the allow policy.",
    ///            "examples": [
    ///              2401
    ///            ],
    ///            "type": "integer",
    ///            "format": "int32"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "patches": {
    ///      "type": "array",
    ///      "items": {
    ///        "allOf": [
    ///          {
    ///            "$ref":
    /// "#/components/schemas/email-security_UpdateAllowPolicy"
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "$ref":
    /// "#/components/schemas/email-security_AllowPolicyId"
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    },
    ///    "posts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_CreateAllowPolicy"
    ///      }
    ///    },
    ///    "puts": {
    ///      "type": "array",
    ///      "items": {
    ///        "allOf": [
    ///          {
    ///            "$ref":
    /// "#/components/schemas/email-security_CreateAllowPolicy"
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "$ref":
    /// "#/components/schemas/email-security_AllowPolicyId"
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchAllowPoliciesBody {
        pub deletes: ::std::vec::Vec<EmailSecurityBatchAllowPoliciesBodyDeletesItem>,
        pub patches: ::std::vec::Vec<EmailSecurityBatchAllowPoliciesBodyPatchesItem>,
        pub posts: ::std::vec::Vec<EmailSecurityCreateAllowPolicy>,
        pub puts: ::std::vec::Vec<EmailSecurityBatchAllowPoliciesBodyPutsItem>,
    }

    impl EmailSecurityBatchAllowPoliciesBody {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchAllowPoliciesBody {
            Default::default()
        }
    }

    ///`EmailSecurityBatchAllowPoliciesBodyDeletesItem`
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
    ///      "title": "identifier",
    ///      "description": "The unique identifier for the allow policy.",
    ///      "examples": [
    ///        2401
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchAllowPoliciesBodyDeletesItem {
        ///The unique identifier for the allow policy.
        pub id: i32,
    }

    impl EmailSecurityBatchAllowPoliciesBodyDeletesItem {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchAllowPoliciesBodyDeletesItem {
            Default::default()
        }
    }

    ///`EmailSecurityBatchBlockedSendersBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "deletes",
    ///    "patches",
    ///    "posts",
    ///    "puts"
    ///  ],
    ///  "properties": {
    ///    "deletes": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "id"
    ///        ],
    ///        "properties": {
    ///          "id": {
    ///            "title": "identifier",
    ///            "description": "The unique identifier for the allow policy.",
    ///            "examples": [
    ///              2402
    ///            ],
    ///            "type": "integer",
    ///            "format": "int32"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "patches": {
    ///      "type": "array",
    ///      "items": {
    ///        "allOf": [
    ///          {
    ///            "$ref":
    /// "#/components/schemas/email-security_UpdateBlockedSender"
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "$ref":
    /// "#/components/schemas/email-security_BlockedSenderId"
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    },
    ///    "posts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_CreateBlockedSender"
    ///      }
    ///    },
    ///    "puts": {
    ///      "type": "array",
    ///      "items": {
    ///        "allOf": [
    ///          {
    ///            "$ref":
    /// "#/components/schemas/email-security_CreateBlockedSender"
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "$ref":
    /// "#/components/schemas/email-security_BlockedSenderId"
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchBlockedSendersBody {
        pub deletes: ::std::vec::Vec<EmailSecurityBatchBlockedSendersBodyDeletesItem>,
        pub patches: ::std::vec::Vec<EmailSecurityBatchBlockedSendersBodyPatchesItem>,
        pub posts: ::std::vec::Vec<EmailSecurityCreateBlockedSender>,
        pub puts: ::std::vec::Vec<EmailSecurityBatchBlockedSendersBodyPutsItem>,
    }

    impl EmailSecurityBatchBlockedSendersBody {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchBlockedSendersBody {
            Default::default()
        }
    }

    ///`EmailSecurityBatchBlockedSendersBodyDeletesItem`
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
    ///      "title": "identifier",
    ///      "description": "The unique identifier for the allow policy.",
    ///      "examples": [
    ///        2402
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchBlockedSendersBodyDeletesItem {
        ///The unique identifier for the allow policy.
        pub id: i32,
    }

    impl EmailSecurityBatchBlockedSendersBodyDeletesItem {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchBlockedSendersBodyDeletesItem {
            Default::default()
        }
    }

    ///`EmailSecurityBatchSendingDomainRestrictionsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "deletes"
    ///  ],
    ///  "properties": {
    ///    "deletes": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "id"
    ///        ],
    ///        "properties": {
    ///          "id": {
    ///            "title": "identifier",
    ///            "type": "integer",
    ///            "format": "int32"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchSendingDomainRestrictionsBody {
        pub deletes: ::std::vec::Vec<EmailSecurityBatchSendingDomainRestrictionsBodyDeletesItem>,
    }

    impl EmailSecurityBatchSendingDomainRestrictionsBody {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchSendingDomainRestrictionsBody {
            Default::default()
        }
    }

    ///`EmailSecurityBatchSendingDomainRestrictionsBodyDeletesItem`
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
    ///      "title": "identifier",
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchSendingDomainRestrictionsBodyDeletesItem {
        pub id: i32,
    }

    impl EmailSecurityBatchSendingDomainRestrictionsBodyDeletesItem {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchSendingDomainRestrictionsBodyDeletesItem {
            Default::default()
        }
    }

    ///`EmailSecurityBatchTrustedDomainsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "deletes",
    ///    "patches",
    ///    "posts",
    ///    "puts"
    ///  ],
    ///  "properties": {
    ///    "deletes": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "id"
    ///        ],
    ///        "properties": {
    ///          "id": {
    ///            "title": "identifier",
    ///            "description": "The unique identifier for the trusted
    /// domain.",
    ///            "examples": [
    ///              2401
    ///            ],
    ///            "type": "integer",
    ///            "format": "int32"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "patches": {
    ///      "type": "array",
    ///      "items": {
    ///        "allOf": [
    ///          {
    ///            "$ref":
    /// "#/components/schemas/email-security_UpdateTrustedDomain"
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "$ref":
    /// "#/components/schemas/email-security_TrustedDomainId"
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    },
    ///    "posts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_CreateTrustedDomain"
    ///      }
    ///    },
    ///    "puts": {
    ///      "type": "array",
    ///      "items": {
    ///        "allOf": [
    ///          {
    ///            "$ref":
    /// "#/components/schemas/email-security_CreateTrustedDomain"
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "$ref":
    /// "#/components/schemas/email-security_TrustedDomainId"
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchTrustedDomainsBody {
        pub deletes: ::std::vec::Vec<EmailSecurityBatchTrustedDomainsBodyDeletesItem>,
        pub patches: ::std::vec::Vec<EmailSecurityBatchTrustedDomainsBodyPatchesItem>,
        pub posts: ::std::vec::Vec<EmailSecurityCreateTrustedDomain>,
        pub puts: ::std::vec::Vec<EmailSecurityBatchTrustedDomainsBodyPutsItem>,
    }

    impl EmailSecurityBatchTrustedDomainsBody {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchTrustedDomainsBody {
            Default::default()
        }
    }

    ///`EmailSecurityBatchTrustedDomainsBodyDeletesItem`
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
    ///      "title": "identifier",
    ///      "description": "The unique identifier for the trusted domain.",
    ///      "examples": [
    ///        2401
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityBatchTrustedDomainsBodyDeletesItem {
        ///The unique identifier for the trusted domain.
        pub id: i32,
    }

    impl EmailSecurityBatchTrustedDomainsBodyDeletesItem {
        pub fn builder() -> crate::email::builder::EmailSecurityBatchTrustedDomainsBodyDeletesItem {
            Default::default()
        }
    }

    ///The unique identifier for the allow policy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "identifier",
    ///  "description": "The unique identifier for the allow policy.",
    ///  "examples": [
    ///    2402
    ///  ],
    ///  "type": "integer",
    ///  "format": "int32"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailSecurityBlockedSenderId(pub i32);

    impl ::std::ops::Deref for EmailSecurityBlockedSenderId {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityBlockedSenderId> for i32 {
        fn from(value: EmailSecurityBlockedSenderId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i32> for EmailSecurityBlockedSenderId {
        fn from(value: i32) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailSecurityBlockedSenderId {
        type Err = <i32 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityBlockedSenderId {
        type Error = <i32 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailSecurityBlockedSenderId {
        type Error = <i32 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailSecurityBlockedSenderId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`EmailSecurityCreateAllowPolicy`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "comments": "Trust all messages send from test@example.com",
    ///      "is_acceptable_sender": false,
    ///      "is_exempt_recipient": false,
    ///      "is_recipient": false,
    ///      "is_regex": false,
    ///      "is_sender": true,
    ///      "is_spoof": false,
    ///      "is_trusted_sender": true,
    ///      "pattern": "test@example.com",
    ///      "pattern_type": "EMAIL",
    ///      "verify_sender": true
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "is_acceptable_sender",
    ///    "is_exempt_recipient",
    ///    "is_regex",
    ///    "is_trusted_sender",
    ///    "pattern",
    ///    "pattern_type",
    ///    "verify_sender"
    ///  ],
    ///  "properties": {
    ///    "comments": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    },
    ///    "is_acceptable_sender": {
    ///      "description": "Messages from this sender will be exempted from
    /// Spam, Spoof and Bulk dispositions.\nNote: This will not exempt messages
    /// with Malicious or Suspicious dispositions.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_exempt_recipient": {
    ///      "description": "Messages to this recipient will bypass all
    /// detections.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_recipient": {
    ///      "deprecated": true,
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_regex": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_sender": {
    ///      "deprecated": true,
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_spoof": {
    ///      "deprecated": true,
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_trusted_sender": {
    ///      "description": "Messages from this sender will bypass all
    /// detections and link following.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "pattern": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "minLength": 1,
    ///      "x-auditable": true
    ///    },
    ///    "pattern_type": {
    ///      "$ref": "#/components/schemas/email-security_PatternType"
    ///    },
    ///    "verify_sender": {
    ///      "description": "Enforce DMARC, SPF or DKIM authentication.\nWhen
    /// on, Email Security only honors policies that pass authentication.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityCreateAllowPolicy {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<EmailSecurityCreateAllowPolicyComments>,
        ///Messages from this sender will be exempted from Spam, Spoof and Bulk
        /// dispositions. Note: This will not exempt messages with
        /// Malicious or Suspicious dispositions.
        pub is_acceptable_sender: bool,
        ///Messages to this recipient will bypass all detections.
        pub is_exempt_recipient: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_recipient: ::std::option::Option<bool>,
        pub is_regex: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_sender: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_spoof: ::std::option::Option<bool>,
        ///Messages from this sender will bypass all detections and link
        /// following.
        pub is_trusted_sender: bool,
        pub pattern: EmailSecurityCreateAllowPolicyPattern,
        pub pattern_type: EmailSecurityPatternType,
        ///Enforce DMARC, SPF or DKIM authentication.
        ///When on, Email Security only honors policies that pass
        /// authentication.
        pub verify_sender: bool,
    }

    impl EmailSecurityCreateAllowPolicy {
        pub fn builder() -> crate::email::builder::EmailSecurityCreateAllowPolicy {
            Default::default()
        }
    }

    ///`EmailSecurityCreateAllowPolicyComments`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityCreateAllowPolicyComments(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityCreateAllowPolicyComments {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityCreateAllowPolicyComments> for ::std::string::String {
        fn from(value: EmailSecurityCreateAllowPolicyComments) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityCreateAllowPolicyComments {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityCreateAllowPolicyComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityCreateAllowPolicyComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityCreateAllowPolicyComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityCreateAllowPolicyComments {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityCreateAllowPolicyPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityCreateAllowPolicyPattern(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityCreateAllowPolicyPattern {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityCreateAllowPolicyPattern> for ::std::string::String {
        fn from(value: EmailSecurityCreateAllowPolicyPattern) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityCreateAllowPolicyPattern {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityCreateAllowPolicyPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityCreateAllowPolicyPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityCreateAllowPolicyPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityCreateAllowPolicyPattern {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityCreateBlockedSender`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "comments": "block sender with email test@example.com",
    ///      "is_regex": false,
    ///      "pattern": "test@example.com",
    ///      "pattern_type": "EMAIL"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "is_regex",
    ///    "pattern",
    ///    "pattern_type"
    ///  ],
    ///  "properties": {
    ///    "comments": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    },
    ///    "is_regex": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "pattern": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "minLength": 1,
    ///      "x-auditable": true
    ///    },
    ///    "pattern_type": {
    ///      "$ref": "#/components/schemas/email-security_PatternType"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityCreateBlockedSender {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<EmailSecurityCreateBlockedSenderComments>,
        pub is_regex: bool,
        pub pattern: EmailSecurityCreateBlockedSenderPattern,
        pub pattern_type: EmailSecurityPatternType,
    }

    impl EmailSecurityCreateBlockedSender {
        pub fn builder() -> crate::email::builder::EmailSecurityCreateBlockedSender {
            Default::default()
        }
    }

    ///`EmailSecurityCreateBlockedSenderComments`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityCreateBlockedSenderComments(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityCreateBlockedSenderComments {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityCreateBlockedSenderComments> for ::std::string::String {
        fn from(value: EmailSecurityCreateBlockedSenderComments) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityCreateBlockedSenderComments {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityCreateBlockedSenderComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityCreateBlockedSenderComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityCreateBlockedSenderComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityCreateBlockedSenderComments {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityCreateBlockedSenderPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityCreateBlockedSenderPattern(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityCreateBlockedSenderPattern {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityCreateBlockedSenderPattern> for ::std::string::String {
        fn from(value: EmailSecurityCreateBlockedSenderPattern) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityCreateBlockedSenderPattern {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityCreateBlockedSenderPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityCreateBlockedSenderPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityCreateBlockedSenderPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityCreateBlockedSenderPattern {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityCreateDisplayName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "email",
    ///    "is_email_regex",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "email": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "is_email_regex": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityCreateDisplayName {
        pub email: ::std::string::String,
        pub is_email_regex: bool,
        pub name: EmailSecurityCreateDisplayNameName,
    }

    impl EmailSecurityCreateDisplayName {
        pub fn builder() -> crate::email::builder::EmailSecurityCreateDisplayName {
            Default::default()
        }
    }

    ///`EmailSecurityCreateDisplayNameName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityCreateDisplayNameName(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityCreateDisplayNameName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityCreateDisplayNameName> for ::std::string::String {
        fn from(value: EmailSecurityCreateDisplayNameName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityCreateDisplayNameName {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityCreateDisplayNameName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityCreateDisplayNameName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityCreateDisplayNameName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityCreateDisplayNameName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityCreateTrustedDomain`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "comments": null,
    ///      "is_recent": true,
    ///      "is_regex": false,
    ///      "is_similarity": false,
    ///      "pattern": "example.com"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "is_recent",
    ///    "is_regex",
    ///    "is_similarity",
    ///    "pattern"
    ///  ],
    ///  "properties": {
    ///    "comments": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    },
    ///    "is_recent": {
    ///      "description": "Select to prevent recently registered domains from
    /// triggering a\nSuspicious or Malicious disposition.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_regex": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_similarity": {
    ///      "description": "Select for partner or other approved domains that
    /// have similar\nspelling to your connected domains. Prevents listed
    /// domains from\ntriggering a Spoof disposition.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "pattern": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "minLength": 1,
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityCreateTrustedDomain {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<EmailSecurityCreateTrustedDomainComments>,
        ///Select to prevent recently registered domains from triggering a
        ///Suspicious or Malicious disposition.
        pub is_recent: bool,
        pub is_regex: bool,
        ///Select for partner or other approved domains that have similar
        ///spelling to your connected domains. Prevents listed domains from
        ///triggering a Spoof disposition.
        pub is_similarity: bool,
        pub pattern: EmailSecurityCreateTrustedDomainPattern,
    }

    impl EmailSecurityCreateTrustedDomain {
        pub fn builder() -> crate::email::builder::EmailSecurityCreateTrustedDomain {
            Default::default()
        }
    }

    ///`EmailSecurityCreateTrustedDomainBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email-security_CreateTrustedDomain"
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_CreateTrustedDomain"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum EmailSecurityCreateTrustedDomainBody {
        EmailSecurityCreateTrustedDomain(EmailSecurityCreateTrustedDomain),
        Array(::std::vec::Vec<EmailSecurityCreateTrustedDomain>),
    }

    impl ::std::convert::From<EmailSecurityCreateTrustedDomain>
        for EmailSecurityCreateTrustedDomainBody
    {
        fn from(value: EmailSecurityCreateTrustedDomain) -> Self {
            Self::EmailSecurityCreateTrustedDomain(value)
        }
    }

    impl ::std::convert::From<::std::vec::Vec<EmailSecurityCreateTrustedDomain>>
        for EmailSecurityCreateTrustedDomainBody
    {
        fn from(value: ::std::vec::Vec<EmailSecurityCreateTrustedDomain>) -> Self {
            Self::Array(value)
        }
    }

    ///`EmailSecurityCreateTrustedDomainComments`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityCreateTrustedDomainComments(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityCreateTrustedDomainComments {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityCreateTrustedDomainComments> for ::std::string::String {
        fn from(value: EmailSecurityCreateTrustedDomainComments) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityCreateTrustedDomainComments {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityCreateTrustedDomainComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityCreateTrustedDomainComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityCreateTrustedDomainComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityCreateTrustedDomainComments {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityCreateTrustedDomainPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityCreateTrustedDomainPattern(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityCreateTrustedDomainPattern {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityCreateTrustedDomainPattern> for ::std::string::String {
        fn from(value: EmailSecurityCreateTrustedDomainPattern) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityCreateTrustedDomainPattern {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityCreateTrustedDomainPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityCreateTrustedDomainPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityCreateTrustedDomainPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityCreateTrustedDomainPattern {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityCursorWithLegacyResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "count",
    ///    "page",
    ///    "per_page",
    ///    "total_count"
    ///  ],
    ///  "properties": {
    ///    "count": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "next": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "page": {
    ///      "description": "Deprecated: Returns always 0",
    ///      "deprecated": true,
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "per_page": {
    ///      "description": "number of items per page",
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "previous": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "total_count": {
    ///      "description": "Deprecated: Returns always 0",
    ///      "deprecated": true,
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityCursorWithLegacyResultInfo {
        pub count: i32,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next: ::std::option::Option<::std::string::String>,
        ///Deprecated: Returns always 0
        pub page: i32,
        ///number of items per page
        pub per_page: i32,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub previous: ::std::option::Option<::std::string::String>,
        ///Deprecated: Returns always 0
        pub total_count: i32,
    }

    impl EmailSecurityCursorWithLegacyResultInfo {
        pub fn builder() -> crate::email::builder::EmailSecurityCursorWithLegacyResultInfo {
            Default::default()
        }
    }

    ///`EmailSecurityDeleteDomainsBodyItem`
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
    ///      "description": "The unique identifier for the domain.",
    ///      "examples": [
    ///        2400
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityDeleteDomainsBodyItem {
        ///The unique identifier for the domain.
        pub id: i32,
    }

    impl EmailSecurityDeleteDomainsBodyItem {
        pub fn builder() -> crate::email::builder::EmailSecurityDeleteDomainsBodyItem {
            Default::default()
        }
    }

    ///`EmailSecurityDisplayName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "email",
    ///        "is_email_regex",
    ///        "name"
    ///      ],
    ///      "properties": {
    ///        "email": {
    ///          "type": "string",
    ///          "x-auditable": true
    ///        },
    ///        "is_email_regex": {
    ///          "type": "boolean",
    ///          "x-auditable": true
    ///        },
    ///        "name": {
    ///          "type": "string",
    ///          "maxLength": 1024,
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "created_at",
    ///        "id",
    ///        "last_modified"
    ///      ],
    ///      "properties": {
    ///        "comments": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "created_at": {
    ///          "type": "string",
    ///          "format": "date-time"
    ///        },
    ///        "directory_id": {
    ///          "allOf": [
    ///            {
    ///              "type": "integer",
    ///              "format": "int64"
    ///            },
    ///            {
    ///              "type": [
    ///                "integer",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "directory_node_id": {
    ///          "allOf": [
    ///            {
    ///              "type": "integer",
    ///              "format": "int64"
    ///            },
    ///            {
    ///              "type": [
    ///                "integer",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "external_directory_node_id": {
    ///          "deprecated": true,
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "id": {
    ///          "title": "identifier",
    ///          "examples": [
    ///            2403
    ///          ],
    ///          "type": "integer",
    ///          "format": "int32"
    ///        },
    ///        "last_modified": {
    ///          "type": "string",
    ///          "format": "date-time"
    ///        },
    ///        "provenance": {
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
    pub struct EmailSecurityDisplayName {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<::std::string::String>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub directory_id: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub directory_node_id: ::std::option::Option<i64>,
        pub email: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub external_directory_node_id: ::std::option::Option<::std::string::String>,
        pub id: i32,
        pub is_email_regex: bool,
        pub last_modified: ::chrono::DateTime<::chrono::offset::Utc>,
        pub name: EmailSecurityDisplayNameName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub provenance: ::std::option::Option<::std::string::String>,
    }

    impl EmailSecurityDisplayName {
        pub fn builder() -> crate::email::builder::EmailSecurityDisplayName {
            Default::default()
        }
    }

    ///`EmailSecurityDisplayNameName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityDisplayNameName(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityDisplayNameName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityDisplayNameName> for ::std::string::String {
        fn from(value: EmailSecurityDisplayNameName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityDisplayNameName {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityDisplayNameName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityDisplayNameName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityDisplayNameName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityDisplayNameName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityDomain`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "allowed_delivery_modes": [
    ///        "API"
    ///      ],
    ///      "authorization": null,
    ///      "created_at": "2023-11-14T22:13:20Z",
    ///      "dmarc_status": "good",
    ///      "domain": "example.com",
    ///      "drop_dispositions": [
    ///        "MALICIOUS",
    ///        "SPAM"
    ///      ],
    ///      "emails_processed": null,
    ///      "folder": "Inbox",
    ///      "id": 2400,
    ///      "inbox_provider": "Microsoft",
    ///      "integration_id": "a5dbb180-60ea-4578-84bb-d01a5d4e50c3",
    ///      "ip_restrictions": [],
    ///      "last_modified": "2023-11-14T22:13:20Z",
    ///      "lookback_hops": 2,
    ///      "o365_tenant_id": "c3c3239d-8858-47df-9618-0e2d9bdf6aa8",
    ///      "regions": [
    ///        "GLOBAL"
    ///      ],
    ///      "require_tls_inbound": false,
    ///      "require_tls_outbound": true,
    ///      "spf_status": "good",
    ///      "transport": "example.com"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "allowed_delivery_modes",
    ///    "created_at",
    ///    "domain",
    ///    "drop_dispositions",
    ///    "id",
    ///    "ip_restrictions",
    ///    "last_modified",
    ///    "lookback_hops",
    ///    "regions",
    ///    "transport"
    ///  ],
    ///  "properties": {
    ///    "allowed_delivery_modes": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_DeliveryMode"
    ///      }
    ///    },
    ///    "authorization": {
    ///      "allOf": [
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "authorized",
    ///            "timestamp"
    ///          ],
    ///          "properties": {
    ///            "authorized": {
    ///              "type": "boolean"
    ///            },
    ///            "status_message": {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            },
    ///            "timestamp": {
    ///              "type": "string",
    ///              "format": "date-time"
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "type": [
    ///            "object",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "dmarc_status": {
    ///      "allOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "none",
    ///            "good",
    ///            "invalid"
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "domain": {
    ///      "type": "string"
    ///    },
    ///    "drop_dispositions": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///      }
    ///    },
    ///    "emails_processed": {
    ///      "allOf": [
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "timestamp",
    ///            "total_emails_processed",
    ///            "total_emails_processed_previous"
    ///          ],
    ///          "properties": {
    ///            "timestamp": {
    ///              "type": "string",
    ///              "format": "date-time"
    ///            },
    ///            "total_emails_processed": {
    ///              "type": "integer",
    ///              "format": "int32",
    ///              "minimum": 0.0
    ///            },
    ///            "total_emails_processed_previous": {
    ///              "type": "integer",
    ///              "format": "int32",
    ///              "minimum": 0.0
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "type": [
    ///            "object",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "folder": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_ScannableFolder"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "description": "The unique identifier for the domain.",
    ///      "examples": [
    ///        2400
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "inbox_provider": {
    ///      "allOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "Microsoft",
    ///            "Google"
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "integration_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "format": "uuid"
    ///    },
    ///    "ip_restrictions": {
    ///      "examples": [
    ///        [
    ///          "192.0.2.0/24",
    ///          "2001:db8::/32"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "last_modified": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "lookback_hops": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "o365_tenant_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "regions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "enum": [
    ///          "GLOBAL",
    ///          "AU",
    ///          "DE",
    ///          "US"
    ///        ]
    ///      }
    ///    },
    ///    "require_tls_inbound": {
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ]
    ///    },
    ///    "require_tls_outbound": {
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ]
    ///    },
    ///    "spf_status": {
    ///      "allOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "none",
    ///            "good",
    ///            "neutral",
    ///            "open",
    ///            "invalid"
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "transport": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityDomain {
        pub allowed_delivery_modes: ::std::vec::Vec<EmailSecurityDeliveryMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub authorization: ::std::option::Option<EmailSecurityDomainAuthorization>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dmarc_status: ::std::option::Option<EmailSecurityDomainDmarcStatus>,
        pub domain: ::std::string::String,
        pub drop_dispositions: ::std::vec::Vec<EmailSecurityDispositionLabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub emails_processed: ::std::option::Option<EmailSecurityDomainEmailsProcessed>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub folder: ::std::option::Option<EmailSecurityScannableFolder>,
        ///The unique identifier for the domain.
        pub id: i32,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub inbox_provider: ::std::option::Option<EmailSecurityDomainInboxProvider>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub integration_id: ::std::option::Option<::uuid::Uuid>,
        pub ip_restrictions: ::std::vec::Vec<::std::string::String>,
        pub last_modified: ::chrono::DateTime<::chrono::offset::Utc>,
        pub lookback_hops: i32,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub o365_tenant_id: ::std::option::Option<::std::string::String>,
        pub regions: ::std::vec::Vec<EmailSecurityDomainRegionsItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub require_tls_inbound: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub require_tls_outbound: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub spf_status: ::std::option::Option<EmailSecurityDomainSpfStatus>,
        pub transport: ::std::string::String,
    }

    impl EmailSecurityDomain {
        pub fn builder() -> crate::email::builder::EmailSecurityDomain {
            Default::default()
        }
    }

    ///`EmailSecurityDomainAuthorization`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "authorized",
    ///        "timestamp"
    ///      ],
    ///      "properties": {
    ///        "authorized": {
    ///          "type": "boolean"
    ///        },
    ///        "status_message": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "timestamp": {
    ///          "type": "string",
    ///          "format": "date-time"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityDomainAuthorization {
        pub authorized: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status_message: ::std::option::Option<::std::string::String>,
        pub timestamp: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl EmailSecurityDomainAuthorization {
        pub fn builder() -> crate::email::builder::EmailSecurityDomainAuthorization {
            Default::default()
        }
    }

    ///`EmailSecurityDomainEmailsProcessed`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "timestamp",
    ///        "total_emails_processed",
    ///        "total_emails_processed_previous"
    ///      ],
    ///      "properties": {
    ///        "timestamp": {
    ///          "type": "string",
    ///          "format": "date-time"
    ///        },
    ///        "total_emails_processed": {
    ///          "type": "integer",
    ///          "format": "int32",
    ///          "minimum": 0.0
    ///        },
    ///        "total_emails_processed_previous": {
    ///          "type": "integer",
    ///          "format": "int32",
    ///          "minimum": 0.0
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityDomainEmailsProcessed {
        pub timestamp: ::chrono::DateTime<::chrono::offset::Utc>,
        pub total_emails_processed: i32,
        pub total_emails_processed_previous: i32,
    }

    impl EmailSecurityDomainEmailsProcessed {
        pub fn builder() -> crate::email::builder::EmailSecurityDomainEmailsProcessed {
            Default::default()
        }
    }

    ///`EmailSecurityLink`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "href"
    ///  ],
    ///  "properties": {
    ///    "href": {
    ///      "type": "string"
    ///    },
    ///    "text": {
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
    pub struct EmailSecurityLink {
        pub href: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub text: ::std::option::Option<::std::string::String>,
    }

    impl EmailSecurityLink {
        pub fn builder() -> crate::email::builder::EmailSecurityLink {
            Default::default()
        }
    }

    ///`EmailSecurityMailsearchMessage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "action_log": [],
    ///      "alert_id": "4Njp3P0STMz2c02Q-2022-12-30T02:44:49",
    ///      "client_recipients": [
    ///        "email@example.com"
    ///      ],
    ///      "delivery_mode": "DIRECT",
    ///      "detection_reasons": [
    ///        "Selector is a source of spam/uce :
    /// Smtp-Helo-Server-Ip=<b>127.0.0[dot]186</b>"
    ///      ],
    ///      "edf_hash": null,
    ///      "envelope_from": "d1994@example.com",
    ///      "envelope_to": [
    ///        "email@example.com"
    ///      ],
    ///      "final_disposition": "MALICIOUS",
    ///      "findings": null,
    ///      "from": "d1994@example.com",
    ///      "from_name": "Sender Name",
    ///      "htmltext_structure_hash": null,
    ///      "id": "4Njp3P0STMz2c02Q-2022-12-30T02:44:49-2a539d65",
    ///      "is_phish_submission": false,
    ///      "is_quarantined": false,
    ///      "message_id":
    /// "<4VAZPrAdg7IGNxdt1DWRNu0gvOeL_iZiwP4BQfo4DaE.
    /// Yw-woXuugQbeFhBpzwFQtqq_v2v1HOKznoMBqbciQpE@example.com>",
    ///      "postfix_id": "47JJcT1w6GztQV7",
    ///      "postfix_id_outbound": null,
    ///      "properties": {},
    ///      "replyto": "email@example.com",
    ///      "sent_date": "2019-11-21 00:22:01.000000000 +00:00",
    ///      "subject": "listen, I highly recommend u to read that email, just
    /// to ensure not a thing will take place",
    ///      "threat_categories": [
    ///        "IPReputation",
    ///        "ASNReputation"
    ///      ],
    ///      "to": [
    ///        "email@example.com"
    ///      ],
    ///      "to_name": [
    ///        "Recipient Name"
    ///      ],
    ///      "ts": "2019-11-20 23:22:01.000000000 +00:00",
    ///      "validation": {
    ///        "comment": null,
    ///        "dkim": "pass",
    ///        "dmarc": "none",
    ///        "spf": "fail"
    ///      }
    ///    }
    ///  ],
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "action_log",
    ///        "client_recipients",
    ///        "detection_reasons",
    ///        "is_phish_submission",
    ///        "is_quarantined",
    ///        "postfix_id",
    ///        "properties",
    ///        "ts"
    ///      ],
    ///      "properties": {
    ///        "action_log": {},
    ///        "alert_id": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "client_recipients": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "delivery_mode": {
    ///          "allOf": [
    ///            {
    ///              "$ref":
    /// "#/components/schemas/email-security_MessageDeliveryMode"
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "detection_reasons": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "edf_hash": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "envelope_from": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "envelope_to": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "final_disposition": {
    ///          "allOf": [
    ///            {
    ///              "$ref":
    /// "#/components/schemas/email-security_DispositionLabel"
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "findings": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "object",
    ///            "properties": {
    ///              "attachment": {
    ///                "type": [
    ///                  "string",
    ///                  "null"
    ///                ]
    ///              },
    ///              "detail": {
    ///                "type": [
    ///                  "string",
    ///                  "null"
    ///                ]
    ///              },
    ///              "detection": {
    ///                "allOf": [
    ///                  {
    ///                    "$ref":
    /// "#/components/schemas/email-security_DispositionLabel"
    ///                  },
    ///                  {
    ///                    "type": [
    ///                      "string",
    ///                      "null"
    ///                    ]
    ///                  }
    ///                ]
    ///              },
    ///              "field": {
    ///                "type": [
    ///                  "string",
    ///                  "null"
    ///                ]
    ///              },
    ///              "name": {
    ///                "type": [
    ///                  "string",
    ///                  "null"
    ///                ]
    ///              },
    ///              "portion": {
    ///                "type": [
    ///                  "string",
    ///                  "null"
    ///                ]
    ///              },
    ///              "reason": {
    ///                "type": [
    ///                  "string",
    ///                  "null"
    ///                ]
    ///              },
    ///              "score": {
    ///                "type": [
    ///                  "number",
    ///                  "null"
    ///                ],
    ///                "format": "double"
    ///              },
    ///              "value": {
    ///                "type": [
    ///                  "string",
    ///                  "null"
    ///                ]
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "from": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "from_name": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "htmltext_structure_hash": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "is_phish_submission": {
    ///          "type": "boolean"
    ///        },
    ///        "is_quarantined": {
    ///          "type": "boolean"
    ///        },
    ///        "message_id": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "postfix_id": {
    ///          "$ref": "#/components/schemas/email-security_PostfixId"
    ///        },
    ///        "postfix_id_outbound": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "properties": {
    ///            "allowlisted_pattern": {
    ///              "type": "string"
    ///            },
    ///            "allowlisted_pattern_type": {
    ///              "allOf": [
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "quarantine_release",
    ///                    "acceptable_sender",
    ///                    "allowed_sender",
    ///                    "allowed_recipient",
    ///                    "domain_similarity",
    ///                    "domain_recency",
    ///                    "managed_acceptable_sender",
    ///                    "outbound_ndr"
    ///                  ]
    ///                }
    ///              ]
    ///            },
    ///            "blocklisted_message": {
    ///              "type": "boolean"
    ///            },
    ///            "blocklisted_pattern": {
    ///              "type": "string"
    ///            },
    ///            "whitelisted_pattern_type": {
    ///              "allOf": [
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "quarantine_release",
    ///                    "acceptable_sender",
    ///                    "allowed_sender",
    ///                    "allowed_recipient",
    ///                    "domain_similarity",
    ///                    "domain_recency",
    ///                    "managed_acceptable_sender",
    ///                    "outbound_ndr"
    ///                  ]
    ///                }
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        "replyto": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "sent_date": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "subject": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "threat_categories": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "to": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "to_name": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "ts": {
    ///          "type": "string"
    ///        },
    ///        "validation": {
    ///          "allOf": [
    ///            {
    ///              "type": "object",
    ///              "properties": {
    ///                "comment": {
    ///                  "type": [
    ///                    "string",
    ///                    "null"
    ///                  ]
    ///                },
    ///                "dkim": {
    ///                  "allOf": [
    ///                    {
    ///                      "$ref":
    /// "#/components/schemas/email-security_ValidationStatus"
    ///                    },
    ///                    {
    ///                      "type": [
    ///                        "string",
    ///                        "null"
    ///                      ]
    ///                    }
    ///                  ]
    ///                },
    ///                "dmarc": {
    ///                  "allOf": [
    ///                    {
    ///                      "$ref":
    /// "#/components/schemas/email-security_ValidationStatus"
    ///                    },
    ///                    {
    ///                      "type": [
    ///                        "string",
    ///                        "null"
    ///                      ]
    ///                    }
    ///                  ]
    ///                },
    ///                "spf": {
    ///                  "allOf": [
    ///                    {
    ///                      "$ref":
    /// "#/components/schemas/email-security_ValidationStatus"
    ///                    },
    ///                    {
    ///                      "type": [
    ///                        "string",
    ///                        "null"
    ///                      ]
    ///                    }
    ///                  ]
    ///                }
    ///              }
    ///            },
    ///            {
    ///              "type": [
    ///                "object",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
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
    pub struct EmailSecurityMailsearchMessage {
        pub action_log: ::serde_json::Value,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub alert_id: ::std::option::Option<::std::string::String>,
        pub client_recipients: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_mode: ::std::option::Option<EmailSecurityMessageDeliveryMode>,
        pub detection_reasons: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub edf_hash: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub envelope_from: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub envelope_to: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub final_disposition: ::std::option::Option<EmailSecurityDispositionLabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub findings:
            ::std::option::Option<::std::vec::Vec<EmailSecurityMailsearchMessageFindingsItem>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub from: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub from_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub htmltext_structure_hash: ::std::option::Option<::std::string::String>,
        pub id: ::std::string::String,
        pub is_phish_submission: bool,
        pub is_quarantined: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub message_id: ::std::option::Option<::std::string::String>,
        pub postfix_id: EmailSecurityPostfixId,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub postfix_id_outbound: ::std::option::Option<::std::string::String>,
        pub properties: EmailSecurityMailsearchMessageProperties,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub replyto: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sent_date: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subject: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub threat_categories: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub to: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub to_name: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        pub ts: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation: ::std::option::Option<EmailSecurityMailsearchMessageValidation>,
    }

    impl EmailSecurityMailsearchMessage {
        pub fn builder() -> crate::email::builder::EmailSecurityMailsearchMessage {
            Default::default()
        }
    }

    ///`EmailSecurityMailsearchMessageFindingsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "attachment": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "detail": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "detection": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "field": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "name": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "portion": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "reason": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "score": {
    ///      "type": [
    ///        "number",
    ///        "null"
    ///      ],
    ///      "format": "double"
    ///    },
    ///    "value": {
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
    pub struct EmailSecurityMailsearchMessageFindingsItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attachment: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub detail: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub detection: ::std::option::Option<EmailSecurityDispositionLabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub field: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub portion: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reason: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub score: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for EmailSecurityMailsearchMessageFindingsItem {
        fn default() -> Self {
            Self {
                attachment: Default::default(),
                detail: Default::default(),
                detection: Default::default(),
                field: Default::default(),
                name: Default::default(),
                portion: Default::default(),
                reason: Default::default(),
                score: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl EmailSecurityMailsearchMessageFindingsItem {
        pub fn builder() -> crate::email::builder::EmailSecurityMailsearchMessageFindingsItem {
            Default::default()
        }
    }

    ///`EmailSecurityMailsearchMessageProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "allowlisted_pattern": {
    ///      "type": "string"
    ///    },
    ///    "allowlisted_pattern_type": {
    ///      "allOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "quarantine_release",
    ///            "acceptable_sender",
    ///            "allowed_sender",
    ///            "allowed_recipient",
    ///            "domain_similarity",
    ///            "domain_recency",
    ///            "managed_acceptable_sender",
    ///            "outbound_ndr"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "blocklisted_message": {
    ///      "type": "boolean"
    ///    },
    ///    "blocklisted_pattern": {
    ///      "type": "string"
    ///    },
    ///    "whitelisted_pattern_type": {
    ///      "allOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "quarantine_release",
    ///            "acceptable_sender",
    ///            "allowed_sender",
    ///            "allowed_recipient",
    ///            "domain_similarity",
    ///            "domain_recency",
    ///            "managed_acceptable_sender",
    ///            "outbound_ndr"
    ///          ]
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityMailsearchMessageProperties {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowlisted_pattern: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowlisted_pattern_type:
            ::std::option::Option<EmailSecurityMailsearchMessagePropertiesAllowlistedPatternType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub blocklisted_message: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub blocklisted_pattern: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub whitelisted_pattern_type:
            ::std::option::Option<EmailSecurityMailsearchMessagePropertiesWhitelistedPatternType>,
    }

    impl ::std::default::Default for EmailSecurityMailsearchMessageProperties {
        fn default() -> Self {
            Self {
                allowlisted_pattern: Default::default(),
                allowlisted_pattern_type: Default::default(),
                blocklisted_message: Default::default(),
                blocklisted_pattern: Default::default(),
                whitelisted_pattern_type: Default::default(),
            }
        }
    }

    impl EmailSecurityMailsearchMessageProperties {
        pub fn builder() -> crate::email::builder::EmailSecurityMailsearchMessageProperties {
            Default::default()
        }
    }

    ///`EmailSecurityMailsearchMessageValidation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "comment": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "dkim": {
    ///          "allOf": [
    ///            {
    ///              "$ref":
    /// "#/components/schemas/email-security_ValidationStatus"
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "dmarc": {
    ///          "allOf": [
    ///            {
    ///              "$ref":
    /// "#/components/schemas/email-security_ValidationStatus"
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "spf": {
    ///          "allOf": [
    ///            {
    ///              "$ref":
    /// "#/components/schemas/email-security_ValidationStatus"
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityMailsearchMessageValidation {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dkim: ::std::option::Option<EmailSecurityValidationStatus>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dmarc: ::std::option::Option<EmailSecurityValidationStatus>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub spf: ::std::option::Option<EmailSecurityValidationStatus>,
    }

    impl ::std::default::Default for EmailSecurityMailsearchMessageValidation {
        fn default() -> Self {
            Self {
                comment: Default::default(),
                dkim: Default::default(),
                dmarc: Default::default(),
                spf: Default::default(),
            }
        }
    }

    impl EmailSecurityMailsearchMessageValidation {
        pub fn builder() -> crate::email::builder::EmailSecurityMailsearchMessageValidation {
            Default::default()
        }
    }

    ///`EmailSecurityMessage`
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
    ///      "type": "integer",
    ///      "format": "int32",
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
    pub struct EmailSecurityMessage {
        pub code: i32,
        pub message: ::std::string::String,
    }

    impl EmailSecurityMessage {
        pub fn builder() -> crate::email::builder::EmailSecurityMessage {
            Default::default()
        }
    }

    ///`EmailSecurityMessageHeader`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "value": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityMessageHeader {
        pub name: ::std::string::String,
        pub value: ::std::string::String,
    }

    impl EmailSecurityMessageHeader {
        pub fn builder() -> crate::email::builder::EmailSecurityMessageHeader {
            Default::default()
        }
    }

    ///`EmailSecurityMoveResponseItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "completed_timestamp",
    ///    "item_count",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "completed_timestamp": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "destination": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "item_count": {
    ///      "deprecated": true,
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "message_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "operation": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "recipient": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "status": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "success": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityMoveResponseItem {
        pub completed_timestamp: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub destination: ::std::option::Option<::std::string::String>,
        pub item_count: i32,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub message_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub operation: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub recipient: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<::std::string::String>,
        pub success: bool,
    }

    impl EmailSecurityMoveResponseItem {
        pub fn builder() -> crate::email::builder::EmailSecurityMoveResponseItem {
            Default::default()
        }
    }

    ///`EmailSecurityPhishGuardReport`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "content",
    ///    "created_at",
    ///    "disposition",
    ///    "fields",
    ///    "id",
    ///    "priority",
    ///    "title",
    ///    "ts",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "content": {
    ///      "type": "string"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "disposition": {
    ///      "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///    },
    ///    "fields": {
    ///      "type": "object",
    ///      "required": [
    ///        "to",
    ///        "ts"
    ///      ],
    ///      "properties": {
    ///        "from": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "postfix_id": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "to": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "ts": {
    ///          "type": "string",
    ///          "format": "date-time"
    ///        }
    ///      }
    ///    },
    ///    "id": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "priority": {
    ///      "type": "string"
    ///    },
    ///    "tags": {
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_PhishGuardReportTag"
    ///      }
    ///    },
    ///    "title": {
    ///      "type": "string"
    ///    },
    ///    "ts": {
    ///      "type": "string",
    ///      "format": "date-time"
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
    pub struct EmailSecurityPhishGuardReport {
        pub content: ::std::string::String,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub disposition: EmailSecurityDispositionLabel,
        pub fields: EmailSecurityPhishGuardReportFields,
        pub id: i32,
        pub priority: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tags: ::std::option::Option<::std::vec::Vec<EmailSecurityPhishGuardReportTag>>,
        pub title: ::std::string::String,
        pub ts: ::chrono::DateTime<::chrono::offset::Utc>,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl EmailSecurityPhishGuardReport {
        pub fn builder() -> crate::email::builder::EmailSecurityPhishGuardReport {
            Default::default()
        }
    }

    ///`EmailSecurityPhishGuardReportFields`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "to",
    ///    "ts"
    ///  ],
    ///  "properties": {
    ///    "from": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "postfix_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "to": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "ts": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityPhishGuardReportFields {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub from: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub postfix_id: ::std::option::Option<::std::string::String>,
        pub to: ::std::vec::Vec<::std::string::String>,
        pub ts: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl EmailSecurityPhishGuardReportFields {
        pub fn builder() -> crate::email::builder::EmailSecurityPhishGuardReportFields {
            Default::default()
        }
    }

    ///`EmailSecurityPhishGuardReportTag`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "category",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "category": {
    ///      "type": "string"
    ///    },
    ///    "value": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityPhishGuardReportTag {
        pub category: ::std::string::String,
        pub value: ::std::string::String,
    }

    impl EmailSecurityPhishGuardReportTag {
        pub fn builder() -> crate::email::builder::EmailSecurityPhishGuardReportTag {
            Default::default()
        }
    }

    ///`EmailSecurityPostBulkMessageMoveBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "destination"
    ///  ],
    ///  "properties": {
    ///    "destination": {
    ///      "type": "string",
    ///      "enum": [
    ///        "Inbox",
    ///        "JunkEmail",
    ///        "DeletedItems",
    ///        "RecoverableItemsDeletions",
    ///        "RecoverableItemsPurges"
    ///      ]
    ///    },
    ///    "ids": {
    ///      "description": "List of message IDs to move.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    },
    ///    "postfix_ids": {
    ///      "description": "Deprecated: Use `ids` instead. List of message IDs
    /// to move.",
    ///      "deprecated": true,
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_PostfixId"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityPostBulkMessageMoveBody {
        pub destination: EmailSecurityPostBulkMessageMoveBodyDestination,
        ///List of message IDs to move.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub ids: ::std::vec::Vec<::std::string::String>,
        ///Deprecated: Use `ids` instead. List of message IDs to move.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub postfix_ids: ::std::vec::Vec<EmailSecurityPostfixId>,
    }

    impl EmailSecurityPostBulkMessageMoveBody {
        pub fn builder() -> crate::email::builder::EmailSecurityPostBulkMessageMoveBody {
            Default::default()
        }
    }

    ///`EmailSecurityPostMessageMoveBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "destination"
    ///  ],
    ///  "properties": {
    ///    "destination": {
    ///      "type": "string",
    ///      "enum": [
    ///        "Inbox",
    ///        "JunkEmail",
    ///        "DeletedItems",
    ///        "RecoverableItemsDeletions",
    ///        "RecoverableItemsPurges"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityPostMessageMoveBody {
        pub destination: EmailSecurityPostMessageMoveBodyDestination,
    }

    impl EmailSecurityPostMessageMoveBody {
        pub fn builder() -> crate::email::builder::EmailSecurityPostMessageMoveBody {
            Default::default()
        }
    }

    ///`EmailSecurityPostPreviewBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "postfix_id"
    ///  ],
    ///  "properties": {
    ///    "postfix_id": {
    ///      "$ref": "#/components/schemas/email-security_PostfixId"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityPostPreviewBody {
        pub postfix_id: EmailSecurityPostfixId,
    }

    impl EmailSecurityPostPreviewBody {
        pub fn builder() -> crate::email::builder::EmailSecurityPostPreviewBody {
            Default::default()
        }
    }

    ///`EmailSecurityPostReclassifyBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "expected_disposition"
    ///  ],
    ///  "properties": {
    ///    "eml_content": {
    ///      "description": "Base64 encoded content of the EML file",
    ///      "type": "string"
    ///    },
    ///    "escalated_submission_id": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "expected_disposition": {
    ///      "type": "string",
    ///      "enum": [
    ///        "NONE",
    ///        "BULK",
    ///        "MALICIOUS",
    ///        "SPAM",
    ///        "SPOOF",
    ///        "SUSPICIOUS"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityPostReclassifyBody {
        ///Base64 encoded content of the EML file
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub eml_content: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub escalated_submission_id: ::std::option::Option<::std::string::String>,
        pub expected_disposition: EmailSecurityPostReclassifyBodyExpectedDisposition,
    }

    impl EmailSecurityPostReclassifyBody {
        pub fn builder() -> crate::email::builder::EmailSecurityPostReclassifyBody {
            Default::default()
        }
    }

    ///`EmailSecurityReleaseResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "delivered": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "failed": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "undelivered": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "postfix_id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "postfix_id": {
    ///          "$ref": "#/components/schemas/email-security_PostfixId"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityReleaseResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivered: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub failed: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        pub id: ::std::string::String,
        pub postfix_id: EmailSecurityPostfixId,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub undelivered: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    }

    impl EmailSecurityReleaseResponse {
        pub fn builder() -> crate::email::builder::EmailSecurityReleaseResponse {
            Default::default()
        }
    }

    ///`EmailSecurityResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "count",
    ///    "page",
    ///    "per_page",
    ///    "total_count"
    ///  ],
    ///  "properties": {
    ///    "count": {
    ///      "description": "Total number of results for the requested service",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "page": {
    ///      "description": "Current page within paginated list of results",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page of results",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "total_count": {
    ///      "description": "Total results available without any search
    /// parameters",
    ///      "examples": [
    ///        2000
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityResultInfo {
        ///Total number of results for the requested service
        pub count: i32,
        ///Current page within paginated list of results
        pub page: i32,
        ///Number of results per page of results
        pub per_page: i32,
        ///Total results available without any search parameters
        pub total_count: i32,
    }

    impl EmailSecurityResultInfo {
        pub fn builder() -> crate::email::builder::EmailSecurityResultInfo {
            Default::default()
        }
    }

    ///`EmailSecuritySubmission`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "requested_ts",
    ///    "submission_id"
    ///  ],
    ///  "properties": {
    ///    "original_disposition": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "original_edf_hash": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "outcome": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "outcome_disposition": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "requested_by": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "requested_disposition": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "requested_ts": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "status": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "subject": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "submission_id": {
    ///      "type": "string"
    ///    },
    ///    "type": {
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
    pub struct EmailSecuritySubmission {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub original_disposition: ::std::option::Option<EmailSecurityDispositionLabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub original_edf_hash: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub outcome: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub outcome_disposition: ::std::option::Option<EmailSecurityDispositionLabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_by: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_disposition: ::std::option::Option<EmailSecurityDispositionLabel>,
        pub requested_ts: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subject: ::std::option::Option<::std::string::String>,
        pub submission_id: ::std::string::String,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<::std::string::String>,
    }

    impl EmailSecuritySubmission {
        pub fn builder() -> crate::email::builder::EmailSecuritySubmission {
            Default::default()
        }
    }

    ///`EmailSecurityThreatCategory`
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
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "id": {
    ///      "type": "integer",
    ///      "format": "int64"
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
    pub struct EmailSecurityThreatCategory {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub id: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
    }

    impl EmailSecurityThreatCategory {
        pub fn builder() -> crate::email::builder::EmailSecurityThreatCategory {
            Default::default()
        }
    }

    ///`EmailSecurityTraceLine`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "lineno",
    ///    "message",
    ///    "ts"
    ///  ],
    ///  "properties": {
    ///    "lineno": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    },
    ///    "ts": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailSecurityTraceLine {
        pub lineno: i64,
        pub message: ::std::string::String,
        pub ts: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl EmailSecurityTraceLine {
        pub fn builder() -> crate::email::builder::EmailSecurityTraceLine {
            Default::default()
        }
    }

    ///The unique identifier for the trusted domain.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "identifier",
    ///  "description": "The unique identifier for the trusted domain.",
    ///  "examples": [
    ///    2401
    ///  ],
    ///  "type": "integer",
    ///  "format": "int32"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailSecurityTrustedDomainId(pub i32);

    impl ::std::ops::Deref for EmailSecurityTrustedDomainId {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityTrustedDomainId> for i32 {
        fn from(value: EmailSecurityTrustedDomainId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i32> for EmailSecurityTrustedDomainId {
        fn from(value: i32) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailSecurityTrustedDomainId {
        type Err = <i32 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityTrustedDomainId {
        type Error = <i32 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailSecurityTrustedDomainId {
        type Error = <i32 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailSecurityTrustedDomainId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`EmailSecurityUpdateAllowPolicy`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "comments": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    },
    ///    "is_acceptable_sender": {
    ///      "description": "Messages from this sender will be exempted from
    /// Spam, Spoof and Bulk dispositions.\nNote: This will not exempt messages
    /// with Malicious or Suspicious dispositions.",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "is_exempt_recipient": {
    ///      "description": "Messages to this recipient will bypass all
    /// detections.",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "is_regex": {
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "is_trusted_sender": {
    ///      "description": "Messages from this sender will bypass all
    /// detections and link following.",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "pattern": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "minLength": 1,
    ///      "x-auditable": true
    ///    },
    ///    "pattern_type": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_PatternType"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "verify_sender": {
    ///      "description": "Enforce DMARC, SPF or DKIM authentication.\nWhen
    /// on, Email Security only honors policies that pass authentication.",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityUpdateAllowPolicy {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<EmailSecurityUpdateAllowPolicyComments>,
        ///Messages from this sender will be exempted from Spam, Spoof and Bulk
        /// dispositions. Note: This will not exempt messages with
        /// Malicious or Suspicious dispositions.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_acceptable_sender: ::std::option::Option<bool>,
        ///Messages to this recipient will bypass all detections.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_exempt_recipient: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_regex: ::std::option::Option<bool>,
        ///Messages from this sender will bypass all detections and link
        /// following.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_trusted_sender: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pattern: ::std::option::Option<EmailSecurityUpdateAllowPolicyPattern>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pattern_type: ::std::option::Option<EmailSecurityPatternType>,
        ///Enforce DMARC, SPF or DKIM authentication.
        ///When on, Email Security only honors policies that pass
        /// authentication.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub verify_sender: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for EmailSecurityUpdateAllowPolicy {
        fn default() -> Self {
            Self {
                comments: Default::default(),
                is_acceptable_sender: Default::default(),
                is_exempt_recipient: Default::default(),
                is_regex: Default::default(),
                is_trusted_sender: Default::default(),
                pattern: Default::default(),
                pattern_type: Default::default(),
                verify_sender: Default::default(),
            }
        }
    }

    impl EmailSecurityUpdateAllowPolicy {
        pub fn builder() -> crate::email::builder::EmailSecurityUpdateAllowPolicy {
            Default::default()
        }
    }

    ///`EmailSecurityUpdateAllowPolicyComments`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateAllowPolicyComments(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateAllowPolicyComments {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateAllowPolicyComments> for ::std::string::String {
        fn from(value: EmailSecurityUpdateAllowPolicyComments) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateAllowPolicyComments {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateAllowPolicyComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityUpdateAllowPolicyComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityUpdateAllowPolicyComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateAllowPolicyComments {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityUpdateAllowPolicyPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateAllowPolicyPattern(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateAllowPolicyPattern {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateAllowPolicyPattern> for ::std::string::String {
        fn from(value: EmailSecurityUpdateAllowPolicyPattern) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateAllowPolicyPattern {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateAllowPolicyPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityUpdateAllowPolicyPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityUpdateAllowPolicyPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateAllowPolicyPattern {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityUpdateBlockedSender`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "comments": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "is_regex": {
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "pattern": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "minLength": 1,
    ///      "x-auditable": true
    ///    },
    ///    "pattern_type": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_PatternType"
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityUpdateBlockedSender {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_regex: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pattern: ::std::option::Option<EmailSecurityUpdateBlockedSenderPattern>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pattern_type: ::std::option::Option<EmailSecurityPatternType>,
    }

    impl ::std::default::Default for EmailSecurityUpdateBlockedSender {
        fn default() -> Self {
            Self {
                comments: Default::default(),
                is_regex: Default::default(),
                pattern: Default::default(),
                pattern_type: Default::default(),
            }
        }
    }

    impl EmailSecurityUpdateBlockedSender {
        pub fn builder() -> crate::email::builder::EmailSecurityUpdateBlockedSender {
            Default::default()
        }
    }

    ///`EmailSecurityUpdateBlockedSenderPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateBlockedSenderPattern(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateBlockedSenderPattern {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateBlockedSenderPattern> for ::std::string::String {
        fn from(value: EmailSecurityUpdateBlockedSenderPattern) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateBlockedSenderPattern {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateBlockedSenderPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityUpdateBlockedSenderPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityUpdateBlockedSenderPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateBlockedSenderPattern {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityUpdateDisplayNameBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "email": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "is_email_regex": {
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityUpdateDisplayNameBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_email_regex: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailSecurityUpdateDisplayNameBodyName>,
    }

    impl ::std::default::Default for EmailSecurityUpdateDisplayNameBody {
        fn default() -> Self {
            Self {
                email: Default::default(),
                is_email_regex: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl EmailSecurityUpdateDisplayNameBody {
        pub fn builder() -> crate::email::builder::EmailSecurityUpdateDisplayNameBody {
            Default::default()
        }
    }

    ///`EmailSecurityUpdateDisplayNameBodyName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateDisplayNameBodyName(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateDisplayNameBodyName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateDisplayNameBodyName> for ::std::string::String {
        fn from(value: EmailSecurityUpdateDisplayNameBodyName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateDisplayNameBodyName {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateDisplayNameBodyName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityUpdateDisplayNameBodyName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityUpdateDisplayNameBodyName {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateDisplayNameBodyName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityUpdateDomainBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "ip_restrictions"
    ///  ],
    ///  "properties": {
    ///    "allowed_delivery_modes": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_DeliveryMode"
    ///      }
    ///    },
    ///    "domain": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "drop_dispositions": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/email-security_DispositionLabel"
    ///      }
    ///    },
    ///    "folder": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/email-security_ScannableFolder"
    ///        }
    ///      ]
    ///    },
    ///    "integration_id": {
    ///      "type": "string",
    ///      "format": "uuid",
    ///      "x-auditable": true
    ///    },
    ///    "ip_restrictions": {
    ///      "examples": [
    ///        [
    ///          "192.0.2.0/24",
    ///          "2001:db8::/32"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    },
    ///    "lookback_hops": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "maximum": 20.0,
    ///      "minimum": 1.0,
    ///      "x-auditable": true
    ///    },
    ///    "regions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "enum": [
    ///          "GLOBAL",
    ///          "AU",
    ///          "DE",
    ///          "US"
    ///        ]
    ///      }
    ///    },
    ///    "require_tls_inbound": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "require_tls_outbound": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "transport": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityUpdateDomainBody {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub allowed_delivery_modes: ::std::vec::Vec<EmailSecurityDeliveryMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub domain: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub drop_dispositions: ::std::vec::Vec<EmailSecurityDispositionLabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub folder: ::std::option::Option<EmailSecurityScannableFolder>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub integration_id: ::std::option::Option<::uuid::Uuid>,
        pub ip_restrictions: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lookback_hops: ::std::option::Option<::std::num::NonZeroU32>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub regions: ::std::vec::Vec<EmailSecurityUpdateDomainBodyRegionsItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub require_tls_inbound: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub require_tls_outbound: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub transport: ::std::option::Option<::std::string::String>,
    }

    impl EmailSecurityUpdateDomainBody {
        pub fn builder() -> crate::email::builder::EmailSecurityUpdateDomainBody {
            Default::default()
        }
    }

    ///`EmailSecurityUpdateTrustedDomain`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "comments": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    },
    ///    "is_recent": {
    ///      "description": "Select to prevent recently registered domains from
    /// triggering a\nSuspicious or Malicious disposition.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_regex": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_similarity": {
    ///      "description": "Select for partner or other approved domains that
    /// have similar\nspelling to your connected domains. Prevents listed
    /// domains from\ntriggering a Spoof disposition.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "pattern": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "minLength": 1,
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityUpdateTrustedDomain {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<EmailSecurityUpdateTrustedDomainComments>,
        ///Select to prevent recently registered domains from triggering a
        ///Suspicious or Malicious disposition.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_recent: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_regex: ::std::option::Option<bool>,
        ///Select for partner or other approved domains that have similar
        ///spelling to your connected domains. Prevents listed domains from
        ///triggering a Spoof disposition.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_similarity: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pattern: ::std::option::Option<EmailSecurityUpdateTrustedDomainPattern>,
    }

    impl ::std::default::Default for EmailSecurityUpdateTrustedDomain {
        fn default() -> Self {
            Self {
                comments: Default::default(),
                is_recent: Default::default(),
                is_regex: Default::default(),
                is_similarity: Default::default(),
                pattern: Default::default(),
            }
        }
    }

    impl EmailSecurityUpdateTrustedDomain {
        pub fn builder() -> crate::email::builder::EmailSecurityUpdateTrustedDomain {
            Default::default()
        }
    }

    ///`EmailSecurityUpdateTrustedDomainBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "comments": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    },
    ///    "is_recent": {
    ///      "description": "Select to prevent recently registered domains from
    /// triggering a\nSuspicious or Malicious disposition.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_regex": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "is_similarity": {
    ///      "description": "Select for partner or other approved domains that
    /// have similar\nspelling to your connected domains. Prevents listed
    /// domains from\ntriggering a Spoof disposition.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "pattern": {
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "minLength": 1,
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EmailSecurityUpdateTrustedDomainBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comments: ::std::option::Option<EmailSecurityUpdateTrustedDomainBodyComments>,
        ///Select to prevent recently registered domains from triggering a
        ///Suspicious or Malicious disposition.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_recent: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_regex: ::std::option::Option<bool>,
        ///Select for partner or other approved domains that have similar
        ///spelling to your connected domains. Prevents listed domains from
        ///triggering a Spoof disposition.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_similarity: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pattern: ::std::option::Option<EmailSecurityUpdateTrustedDomainBodyPattern>,
    }

    impl ::std::default::Default for EmailSecurityUpdateTrustedDomainBody {
        fn default() -> Self {
            Self {
                comments: Default::default(),
                is_recent: Default::default(),
                is_regex: Default::default(),
                is_similarity: Default::default(),
                pattern: Default::default(),
            }
        }
    }

    impl EmailSecurityUpdateTrustedDomainBody {
        pub fn builder() -> crate::email::builder::EmailSecurityUpdateTrustedDomainBody {
            Default::default()
        }
    }

    ///`EmailSecurityUpdateTrustedDomainBodyComments`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateTrustedDomainBodyComments(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateTrustedDomainBodyComments {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateTrustedDomainBodyComments> for ::std::string::String {
        fn from(value: EmailSecurityUpdateTrustedDomainBodyComments) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateTrustedDomainBodyComments {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateTrustedDomainBodyComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateTrustedDomainBodyComments {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityUpdateTrustedDomainBodyPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateTrustedDomainBodyPattern(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateTrustedDomainBodyPattern {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateTrustedDomainBodyPattern> for ::std::string::String {
        fn from(value: EmailSecurityUpdateTrustedDomainBodyPattern) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateTrustedDomainBodyPattern {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateTrustedDomainBodyPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateTrustedDomainBodyPattern {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityUpdateTrustedDomainComments`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateTrustedDomainComments(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateTrustedDomainComments {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateTrustedDomainComments> for ::std::string::String {
        fn from(value: EmailSecurityUpdateTrustedDomainComments) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateTrustedDomainComments {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateTrustedDomainComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityUpdateTrustedDomainComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityUpdateTrustedDomainComments {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateTrustedDomainComments {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSecurityUpdateTrustedDomainPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct EmailSecurityUpdateTrustedDomainPattern(::std::string::String);

    impl ::std::ops::Deref for EmailSecurityUpdateTrustedDomainPattern {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSecurityUpdateTrustedDomainPattern> for ::std::string::String {
        fn from(value: EmailSecurityUpdateTrustedDomainPattern) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for EmailSecurityUpdateTrustedDomainPattern {
        type Err = crate::email::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailSecurityUpdateTrustedDomainPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EmailSecurityUpdateTrustedDomainPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EmailSecurityUpdateTrustedDomainPattern {
        type Error = crate::email::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::email::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for EmailSecurityUpdateTrustedDomainPattern {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::email::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`EmailSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/email_email_settings_properties"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailSettings(pub EmailEmailSettingsProperties);

    impl ::std::ops::Deref for EmailSettings {
        type Target = EmailEmailSettingsProperties;
        fn deref(&self) -> &EmailEmailSettingsProperties {
            &self.0
        }
    }

    impl ::std::convert::From<EmailSettings> for EmailEmailSettingsProperties {
        fn from(value: EmailSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<EmailEmailSettingsProperties> for EmailSettings {
        fn from(value: EmailEmailSettingsProperties) -> Self {
            Self(value)
        }
    }

    ///`EmailUpdateCatchAllRuleProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "actions",
    ///    "matchers"
    ///  ],
    ///  "properties": {
    ///    "actions": {
    ///      "$ref": "#/components/schemas/email_rule_catchall-actions"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/email_rule_enabled"
    ///    },
    ///    "matchers": {
    ///      "$ref": "#/components/schemas/email_rule_catchall-matchers"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/email_rule_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailUpdateCatchAllRuleProperties {
        pub actions: EmailRuleCatchallActions,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<EmailRuleEnabled>,
        pub matchers: EmailRuleCatchallMatchers,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailRuleName>,
    }

    impl EmailUpdateCatchAllRuleProperties {
        pub fn builder() -> crate::email::builder::EmailUpdateCatchAllRuleProperties {
            Default::default()
        }
    }

    ///`EmailUpdateRuleProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "actions",
    ///    "matchers"
    ///  ],
    ///  "properties": {
    ///    "actions": {
    ///      "$ref": "#/components/schemas/email_rule_actions"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/email_rule_enabled"
    ///    },
    ///    "matchers": {
    ///      "$ref": "#/components/schemas/email_rule_matchers"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/email_rule_name"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/email_rule_priority"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EmailUpdateRuleProperties {
        pub actions: EmailRuleActions,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<EmailRuleEnabled>,
        pub matchers: EmailRuleMatchers,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailRuleName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<EmailRulePriority>,
    }

    impl EmailUpdateRuleProperties {
        pub fn builder() -> crate::email::builder::EmailUpdateRuleProperties {
            Default::default()
        }
    }

    ///The date and time the destination address has been verified. Null means
    /// not verified yet.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The date and time the destination address has been
    /// verified. Null means not verified yet.",
    ///  "readOnly": true,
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
    pub struct EmailVerified(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for EmailVerified {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<EmailVerified> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: EmailVerified) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for EmailVerified {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailVerified {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailVerified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailVerified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailVerified {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`EmailZoneId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/email_identifier"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct EmailZoneId(pub EmailIdentifier);

    impl ::std::ops::Deref for EmailZoneId {
        type Target = EmailIdentifier;
        fn deref(&self) -> &EmailIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<EmailZoneId> for EmailIdentifier {
        fn from(value: EmailZoneId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<EmailIdentifier> for EmailZoneId {
        fn from(value: EmailIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for EmailZoneId {
        type Err = <EmailIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for EmailZoneId {
        type Error = <EmailIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for EmailZoneId {
        type Error = <EmailIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for EmailZoneId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
