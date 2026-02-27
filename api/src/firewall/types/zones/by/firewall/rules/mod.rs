use crate::firewall::types::*;

    ///Defines an identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines an identifier.",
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
    pub struct FirewallIdentifier(::std::string::String);

    impl ::std::ops::Deref for FirewallIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallIdentifier> for ::std::string::String {
        fn from(value: FirewallIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallIdentifier {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallRulesCreateFirewallRulesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action",
    ///    "filter"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_action"
    ///    },
    ///    "filter": {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRulesCreateFirewallRulesBody {
        pub action: FirewallAction,
        pub filter: FirewallFilter,
    }

    impl FirewallRulesCreateFirewallRulesBody {
        pub fn builder() -> crate::firewall::builder::FirewallRulesCreateFirewallRulesBody {
            Default::default()
        }
    }

    ///`FirewallRulesDeleteFirewallRulesBody`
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
    ///      "$ref":
    /// "#/components/schemas/firewall_firewall-rules_components-schemas-id"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRulesDeleteFirewallRulesBody {
        pub id: FirewallFirewallRulesComponentsSchemasId,
    }

    impl FirewallRulesDeleteFirewallRulesBody {
        pub fn builder() -> crate::firewall::builder::FirewallRulesDeleteFirewallRulesBody {
            Default::default()
        }
    }

    ///The unique identifier of the firewall rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the firewall rule.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b60"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallRulesListFirewallRulesId(::std::string::String);

    impl ::std::ops::Deref for FirewallRulesListFirewallRulesId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallRulesListFirewallRulesId> for ::std::string::String {
        fn from(value: FirewallRulesListFirewallRulesId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallRulesListFirewallRulesId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallRulesListFirewallRulesId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallRulesListFirewallRulesId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallRulesListFirewallRulesId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallRulesListFirewallRulesId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallRulesUpdateFirewallRulesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "id"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRulesUpdateFirewallRulesBody {
        pub id: ::serde_json::Value,
    }

    impl FirewallRulesUpdateFirewallRulesBody {
        pub fn builder() -> crate::firewall::builder::FirewallRulesUpdateFirewallRulesBody {
            Default::default()
        }
    }

    ///`FirewallRulesUpdatePriorityOfFirewallRulesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "id"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRulesUpdatePriorityOfFirewallRulesBody {
        pub id: ::serde_json::Value,
    }

    impl FirewallRulesUpdatePriorityOfFirewallRulesBody {
        pub fn builder() -> crate::firewall::builder::FirewallRulesUpdatePriorityOfFirewallRulesBody {
            Default::default()
        }
    }

mod by;

pub use by::*;
