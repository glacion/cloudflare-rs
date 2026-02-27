use crate::zero::types::*;

        #[derive(Clone, Debug)]
    pub enum ZeroTrustNetworksSubnetsListSortOrder {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for ZeroTrustNetworksSubnetsListSortOrder {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustNetworksSubnetsListSortOrder {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustNetworksSubnetsListSortOrder {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZeroTrustNetworksSubnetsListSortOrder {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustNetworksSubnetsListSortOrder {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }
