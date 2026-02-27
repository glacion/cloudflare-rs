use crate::organizations::types::*;

    ///`OrganizationsApiOrganizationId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Organization ID",
    ///  "examples": [
    ///    "a7b9c3d2e8f4g1h5i6j0k9l2m3n7o4p8"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[a-f0-9]{32}$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct OrganizationsApiOrganizationId(::std::string::String);

    impl ::std::ops::Deref for OrganizationsApiOrganizationId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<OrganizationsApiOrganizationId> for ::std::string::String {
        fn from(value: OrganizationsApiOrganizationId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for OrganizationsApiOrganizationId {
        type Err = crate::organizations::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-f0-9]{32}$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-f0-9]{32}$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for OrganizationsApiOrganizationId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiOrganizationId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiOrganizationId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for OrganizationsApiOrganizationId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::organizations::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

mod accounts;
mod profile;
mod shares;

pub use accounts::*;
pub use profile::*;
pub use shares::*;
