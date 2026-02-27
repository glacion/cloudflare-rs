use crate::web3::types::*;

        #[derive(Clone, Debug)]
        pub struct Web3CreateRequest {
            description: ::std::result::Result<
                ::std::option::Option<super::Web3Description>,
                ::std::string::String,
            >,
            dnslink: ::std::result::Result<
                ::std::option::Option<super::Web3Dnslink>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::Web3Name, ::std::string::String>,
            target: ::std::result::Result<super::Web3Target, ::std::string::String>,
        }

        impl ::std::default::Default for Web3CreateRequest {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    dnslink: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    target: Err("no value supplied for target".to_string()),
                }
            }
        }

        impl Web3CreateRequest {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Description>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn dnslink<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Dnslink>>,
                T::Error: ::std::fmt::Display,
            {
                self.dnslink = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dnslink: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Name>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn target<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Target>,
                T::Error: ::std::fmt::Display,
            {
                self.target = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3CreateRequest> for super::Web3CreateRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3CreateRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    dnslink: value.dnslink?,
                    name: value.name?,
                    target: value.target?,
                })
            }
        }

        impl ::std::convert::From<super::Web3CreateRequest> for Web3CreateRequest {
            fn from(value: super::Web3CreateRequest) -> Self {
                Self {
                    description: Ok(value.description),
                    dnslink: Ok(value.dnslink),
                    name: Ok(value.name),
                    target: Ok(value.target),
                }
            }
        }

    ///Specify the identifier of the hostname.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the identifier of the hostname.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct Web3Identifier(::std::string::String);

    impl ::std::ops::Deref for Web3Identifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<Web3Identifier> for ::std::string::String {
        fn from(value: Web3Identifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for Web3Identifier {
        type Err = crate::web3::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web3::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3Identifier {
        type Error = crate::web3::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web3::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3Identifier {
        type Error = crate::web3::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web3::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3Identifier {
        type Error = crate::web3::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web3::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for Web3Identifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::web3::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
