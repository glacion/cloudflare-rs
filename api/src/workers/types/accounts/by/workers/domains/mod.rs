use crate::workers::types::*;

    #[serde(transparent)]
    pub struct WorkersAccountIdentifier(pub ::std::string::String);

    impl ::std::ops::Deref for WorkersAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WorkersAccountIdentifier> for ::std::string::String {
        fn from(value: WorkersAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WorkersAccountIdentifier {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WorkersAccountIdentifier {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WorkersAccountIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct WorkersZoneIdentifier(pub ::std::string::String);

    impl ::std::ops::Deref for WorkersZoneIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WorkersZoneIdentifier> for ::std::string::String {
        fn from(value: WorkersZoneIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WorkersZoneIdentifier {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WorkersZoneIdentifier {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WorkersZoneIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
