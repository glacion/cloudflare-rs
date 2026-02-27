use crate::access::types::*;

    impl ::std::convert::From<AccessIdentifier> for AccessAppId {
        fn from(value: AccessIdentifier) -> Self {
            Self::Identifier(value)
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
    pub struct AccessIdentifier(::std::string::String);

    impl ::std::ops::Deref for AccessIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AccessIdentifier> for ::std::string::String {
        fn from(value: AccessIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AccessIdentifier {
        type Err = crate::access::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AccessIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::access::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    impl ::std::convert::From<AccessPolicyReq> for AccessPolicyInitReqPoliciesItem {
        fn from(value: AccessPolicyReq) -> Self {
            Self::AccessPolicyReq(value)
        }
    }

    ///`AccessPolicyReq`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/access_base_policy_req"
    ///    }
    ///  ],
    ///  "properties": {
    ///    "approval_groups": {
    ///      "$ref": "#/components/schemas/access_approval_groups"
    ///    },
    ///    "approval_required": {
    ///      "$ref": "#/components/schemas/access_approval_required"
    ///    },
    ///    "connection_rules": {
    ///      "$ref": "#/components/schemas/access_connection_rules"
    ///    },
    ///    "isolation_required": {
    ///      "$ref": "#/components/schemas/access_isolation_required"
    ///    },
    ///    "mfa_config": {
    ///      "$ref": "#/components/schemas/access_mfa_config"
    ///    },
    ///    "purpose_justification_prompt": {
    ///      "$ref": "#/components/schemas/access_purpose_justification_prompt"
    ///    },
    ///    "purpose_justification_required": {
    ///      "$ref":
    /// "#/components/schemas/access_purpose_justification_required"
    ///    },
    ///    "session_duration": {
    ///      "$ref":
    /// "#/components/schemas/access_components-schemas-session_duration"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AccessPolicyReq {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub approval_groups: ::std::option::Option<AccessApprovalGroups>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub approval_required: ::std::option::Option<AccessApprovalRequired>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub connection_rules: ::std::option::Option<AccessConnectionRules>,
        pub decision: AccessDecision,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub exclude: ::std::option::Option<AccessSchemasExclude>,
        pub include: AccessSchemasInclude,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub isolation_required: ::std::option::Option<AccessIsolationRequired>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mfa_config: ::std::option::Option<AccessMfaConfig>,
        pub name: AccessPolicyComponentsSchemasName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub purpose_justification_prompt: ::std::option::Option<AccessPurposeJustificationPrompt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub purpose_justification_required:
            ::std::option::Option<AccessPurposeJustificationRequired>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub require: ::std::option::Option<AccessSchemasRequire>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_duration: ::std::option::Option<AccessComponentsSchemasSessionDuration>,
    }

    impl AccessPolicyReq {
        pub fn builder() -> crate::access::builder::AccessPolicyReq {
            Default::default()
        }
    }

    impl ::std::convert::From<AccessSchemasIdentifier> for AccessIdentifier {
        fn from(value: AccessSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<AccessIdentifier> for AccessSchemasIdentifier {
        fn from(value: AccessIdentifier) -> Self {
            Self(value)
        }
    }
