use crate::members::types::*;

        #[derive(Clone, Debug)]
    pub enum MembersListStatusItem {
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "canceled")]
        Canceled,
    }

    impl ::std::fmt::Display for MembersListStatusItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Active => f.write_str("active"),
                Self::Canceled => f.write_str("canceled"),
            }
        }
    }

    impl ::std::str::FromStr for MembersListStatusItem {
        type Err = crate::members::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::members::types::error::ConversionError> {
            match value {
                "active" => Ok(Self::Active),
                "canceled" => Ok(Self::Canceled),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for MembersListStatusItem {
        type Error = crate::members::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::members::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for MembersListStatusItem {
        type Error = crate::members::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::members::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for MembersListStatusItem {
        type Error = crate::members::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::members::types::error::ConversionError> {
            value.parse()
        }
    }
