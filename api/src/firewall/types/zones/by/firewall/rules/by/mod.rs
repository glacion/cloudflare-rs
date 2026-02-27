use crate::firewall::types::*;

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
    pub struct FirewallFirewallRulesComponentsSchemasId(::std::string::String);

    impl ::std::ops::Deref for FirewallFirewallRulesComponentsSchemasId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFirewallRulesComponentsSchemasId> for ::std::string::String {
        fn from(value: FirewallFirewallRulesComponentsSchemasId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallFirewallRulesComponentsSchemasId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallFirewallRulesComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallFirewallRulesComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallFirewallRulesComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallFirewallRulesComponentsSchemasId {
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

    ///`FirewallRulesUpdateAFirewallRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action",
    ///    "filter",
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_action"
    ///    },
    ///    "filter": {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_components-schemas-identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRulesUpdateAFirewallRuleBody {
        pub action: FirewallAction,
        pub filter: FirewallFilter,
        pub id: FirewallComponentsSchemasIdentifier,
    }

    impl FirewallRulesUpdateAFirewallRuleBody {
        pub fn builder() -> crate::firewall::builder::FirewallRulesUpdateAFirewallRuleBody {
            Default::default()
        }
    }
