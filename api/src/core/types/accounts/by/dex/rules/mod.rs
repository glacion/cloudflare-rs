use crate::core::types::*;

    ///`DigitalExperienceMonitoringAccountIdentifier`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "examples": [
    ///    "01a7362d577a6c3019a474fd6f485823"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct DigitalExperienceMonitoringAccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for DigitalExperienceMonitoringAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DigitalExperienceMonitoringAccountIdentifier> for ::std::string::String {
        fn from(value: DigitalExperienceMonitoringAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DigitalExperienceMonitoringAccountIdentifier {
        type Err = crate::core::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::core::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DigitalExperienceMonitoringAccountIdentifier {
        type Error = crate::core::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::core::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DigitalExperienceMonitoringAccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::core::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DigitalExperienceMonitoringCreateRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "match",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "match": {
    ///      "description": "The wirefilter expression to match.",
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "description": "The name of the Rule.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DigitalExperienceMonitoringCreateRuleBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///The wirefilter expression to match.
        #[serde(rename = "match")]
        pub match_: ::std::string::String,
        ///The name of the Rule.
        pub name: ::std::string::String,
    }

    impl DigitalExperienceMonitoringCreateRuleBody {
        pub fn builder() -> crate::core::builder::DigitalExperienceMonitoringCreateRuleBody {
            Default::default()
        }
    }
