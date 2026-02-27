use crate::waf::types::*;

        #[derive(Clone, Debug)]
    pub enum WafPackagesListWafPackagesDirection {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for WafPackagesListWafPackagesDirection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for WafPackagesListWafPackagesDirection {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WafPackagesListWafPackagesDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafPackagesListWafPackagesDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafPackagesListWafPackagesDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }
