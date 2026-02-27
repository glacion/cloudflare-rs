use crate::email::types::*;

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

    ///`EmailCreateRuleProperties`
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
    pub struct EmailCreateRuleProperties {
        pub actions: EmailRuleActions,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<EmailRuleEnabled>,
        pub matchers: EmailRuleMatchers,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<EmailRuleName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<EmailRulePriority>,
    }

    impl EmailCreateRuleProperties {
        pub fn builder() -> crate::email::builder::EmailCreateRuleProperties {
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
