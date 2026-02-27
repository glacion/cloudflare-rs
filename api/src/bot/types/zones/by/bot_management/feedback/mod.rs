use crate::bot::types::*;

    ///`BotManagementFeedbackReport`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "expression",
    ///    "first_request_seen_at",
    ///    "last_request_seen_at",
    ///    "requests",
    ///    "requests_by_attribute",
    ///    "requests_by_score",
    ///    "requests_by_score_src",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "readOnly": true,
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "expression": {
    ///      "description": "Wirefilter expression describing the traffic being
    /// reported.",
    ///      "type": "string"
    ///    },
    ///    "first_request_seen_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "last_request_seen_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "requests": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "requests_by_attribute": {
    ///      "$ref": "#/components/schemas/bot-management_requests_by_attribute"
    ///    },
    ///    "requests_by_score": {
    ///      "$ref": "#/components/schemas/bot-management_requests_by_score"
    ///    },
    ///    "requests_by_score_src": {
    ///      "$ref": "#/components/schemas/bot-management_requests_by_score_src"
    ///    },
    ///    "subtype": {
    ///      "type": "string"
    ///    },
    ///    "type": {
    ///      "$ref": "#/components/schemas/bot-management_feedback_type"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementFeedbackReport {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub description: ::std::string::String,
        ///Wirefilter expression describing the traffic being reported.
        pub expression: ::std::string::String,
        pub first_request_seen_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub last_request_seen_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub requests: i64,
        pub requests_by_attribute: BotManagementRequestsByAttribute,
        pub requests_by_score: BotManagementRequestsByScore,
        pub requests_by_score_src: BotManagementRequestsByScoreSrc,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subtype: ::std::option::Option<::std::string::String>,
        #[serde(rename = "type")]
        pub type_: BotManagementFeedbackType,
    }

    impl BotManagementFeedbackReport {
        pub fn builder() -> crate::bot::builder::BotManagementFeedbackReport {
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
    pub struct BotManagementIdentifier(::std::string::String);

    impl ::std::ops::Deref for BotManagementIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementIdentifier> for ::std::string::String {
        fn from(value: BotManagementIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for BotManagementIdentifier {
        type Err = crate::bot::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::bot::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementIdentifier {
        type Error = crate::bot::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::bot::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for BotManagementIdentifier {
        type Error = crate::bot::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::bot::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for BotManagementIdentifier {
        type Error = crate::bot::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::bot::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for BotManagementIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::bot::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
