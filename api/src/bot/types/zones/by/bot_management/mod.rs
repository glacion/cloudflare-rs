use crate::bot::types::*;

    ///`BotManagementConfigSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_bot_fight_mode_config"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/bot-management_sbfm_definitely_config"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_sbfm_likely_config"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/bot-management_bm_subscription_config"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum BotManagementConfigSingle {
        BotFightModeConfig(BotManagementBotFightModeConfig),
        SbfmDefinitelyConfig(BotManagementSbfmDefinitelyConfig),
        SbfmLikelyConfig(BotManagementSbfmLikelyConfig),
        BmSubscriptionConfig(BotManagementBmSubscriptionConfig),
    }

    impl ::std::convert::From<BotManagementBotFightModeConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementBotFightModeConfig) -> Self {
            Self::BotFightModeConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementSbfmDefinitelyConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementSbfmDefinitelyConfig) -> Self {
            Self::SbfmDefinitelyConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementSbfmLikelyConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementSbfmLikelyConfig) -> Self {
            Self::SbfmLikelyConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementBmSubscriptionConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementBmSubscriptionConfig) -> Self {
            Self::BmSubscriptionConfig(value)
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

mod feedback;

pub use feedback::*;
