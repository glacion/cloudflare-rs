use crate::d1::types::*;

    ///Account identifier tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Account identifier tag.",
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
    pub struct D1AccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for D1AccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<D1AccountIdentifier> for ::std::string::String {
        fn from(value: D1AccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for D1AccountIdentifier {
        type Err = crate::d1::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1AccountIdentifier {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for D1AccountIdentifier {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for D1AccountIdentifier {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for D1AccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::d1::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`D1CreateDatabaseBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "jurisdiction": {
    ///      "$ref": "#/components/schemas/d1_jurisdiction"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/d1_database-name"
    ///    },
    ///    "primary_location_hint": {
    ///      "$ref": "#/components/schemas/d1_primary-location-hint"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1CreateDatabaseBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub jurisdiction: ::std::option::Option<D1Jurisdiction>,
        pub name: D1DatabaseName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub primary_location_hint: ::std::option::Option<D1PrimaryLocationHint>,
    }

    impl D1CreateDatabaseBody {
        pub fn builder() -> crate::d1::builder::D1CreateDatabaseBody {
            Default::default()
        }
    }
