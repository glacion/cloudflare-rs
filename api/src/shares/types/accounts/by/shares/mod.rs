use crate::shares::types::*;

    pub enum SharesListDirection {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for SharesListDirection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for SharesListDirection {
        type Err = crate::shares::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::shares::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SharesListDirection {
        type Error = crate::shares::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::shares::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SharesListDirection {
        type Error = crate::shares::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::shares::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SharesListDirection {
        type Error = crate::shares::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::shares::types::error::ConversionError> {
            value.parse()
        }
    }

mod by;

pub use by::*;
