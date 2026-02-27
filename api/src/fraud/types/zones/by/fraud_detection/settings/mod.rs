use crate::fraud::types::*;

    ///`FraudFraudSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "user_profiles": {
    ///      "$ref": "#/components/schemas/fraud_user_profiles_status"
    ///    },
    ///    "username_expressions": {
    ///      "$ref": "#/components/schemas/fraud_username_expressions"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct FraudFraudSettings {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub user_profiles: ::std::option::Option<FraudUserProfilesStatus>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub username_expressions: ::std::option::Option<FraudUsernameExpressions>,
    }

    impl ::std::default::Default for FraudFraudSettings {
        fn default() -> Self {
            Self {
                user_profiles: Default::default(),
                username_expressions: Default::default(),
            }
        }
    }

    impl FraudFraudSettings {
        pub fn builder() -> crate::fraud::builder::FraudFraudSettings {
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
    pub struct FraudIdentifier(::std::string::String);

    impl ::std::ops::Deref for FraudIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FraudIdentifier> for ::std::string::String {
        fn from(value: FraudIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FraudIdentifier {
        type Err = crate::fraud::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::fraud::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FraudIdentifier {
        type Error = crate::fraud::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::fraud::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FraudIdentifier {
        type Error = crate::fraud::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::fraud::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FraudIdentifier {
        type Error = crate::fraud::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::fraud::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FraudIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::fraud::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
