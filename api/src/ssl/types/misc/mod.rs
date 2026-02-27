use crate::ssl::types::*;

    pub enum Ssl {
        #[serde(rename = "off")]
        Off,
        #[serde(rename = "flexible")]
        Flexible,
        #[serde(rename = "full")]
        Full,
        #[serde(rename = "strict")]
        Strict,
        #[serde(rename = "origin_pull")]
        OriginPull,
    }

    impl ::std::fmt::Display for Ssl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Off => f.write_str("off"),
                Self::Flexible => f.write_str("flexible"),
                Self::Full => f.write_str("full"),
                Self::Strict => f.write_str("strict"),
                Self::OriginPull => f.write_str("origin_pull"),
            }
        }
    }

    impl ::std::str::FromStr for Ssl {
        type Err = crate::ssl::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ssl::types::error::ConversionError> {
            match value {
                "off" => Ok(Self::Off),
                "flexible" => Ok(Self::Flexible),
                "full" => Ok(Self::Full),
                "strict" => Ok(Self::Strict),
                "origin_pull" => Ok(Self::OriginPull),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for Ssl {
        type Error = crate::ssl::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ssl::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Ssl {
        type Error = crate::ssl::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ssl::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Ssl {
        type Error = crate::ssl::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ssl::types::error::ConversionError> {
            value.parse()
        }
    }
