use crate::secondary::types::*;

    #[serde(transparent)]
    pub struct SecondaryDnsAccountIdentifier(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsAccountIdentifier> for ::std::string::String {
        fn from(value: SecondaryDnsAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsAccountIdentifier {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsAccountIdentifier {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsAccountIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
