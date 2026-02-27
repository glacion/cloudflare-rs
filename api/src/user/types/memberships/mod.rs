use crate::user::types::*;

        #[derive(Clone, Debug)]
    pub enum UserSAccountMembershipsListMembershipsDirection {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for UserSAccountMembershipsListMembershipsDirection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for UserSAccountMembershipsListMembershipsDirection {
        type Err = crate::user::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UserSAccountMembershipsListMembershipsDirection {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

mod by;

pub use by::*;
