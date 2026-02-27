use crate::lists::types::*;

    ///The Account ID for this resource.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The Account ID for this resource.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ListsAccountId(::std::string::String);

    impl ::std::ops::Deref for ListsAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ListsAccountId> for ::std::string::String {
        fn from(value: ListsAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ListsAccountId {
        type Err = crate::lists::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsAccountId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListsAccountId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListsAccountId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::lists::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ListsCreateAListBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "kind",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "$ref": "#/components/schemas/lists_description"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/lists_kind"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/lists_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsCreateAListBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<ListsDescription>,
        pub kind: ListsKind,
        pub name: ListsName,
    }

    impl ListsCreateAListBody {
        pub fn builder() -> crate::lists::builder::ListsCreateAListBody {
            Default::default()
        }
    }
