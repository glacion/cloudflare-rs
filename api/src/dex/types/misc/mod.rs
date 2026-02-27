use crate::dex::types::*;

    pub enum DexEndpointsHttpTestDetailsInterval {
        #[serde(rename = "minute")]
        Minute,
        #[serde(rename = "hour")]
        Hour,
    }

    impl ::std::fmt::Display for DexEndpointsHttpTestDetailsInterval {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Minute => f.write_str("minute"),
                Self::Hour => f.write_str("hour"),
            }
        }
    }

    impl ::std::str::FromStr for DexEndpointsHttpTestDetailsInterval {
        type Err = crate::dex::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dex::types::error::ConversionError> {
            match value {
                "minute" => Ok(Self::Minute),
                "hour" => Ok(Self::Hour),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for DexEndpointsHttpTestDetailsInterval {
        type Error = crate::dex::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dex::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DexEndpointsHttpTestDetailsInterval {
        type Error = crate::dex::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dex::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DexEndpointsHttpTestDetailsInterval {
        type Error = crate::dex::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dex::types::error::ConversionError> {
            value.parse()
        }
    }
