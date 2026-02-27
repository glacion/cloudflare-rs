use crate::secrets::types::*;

        #[derive(Clone, Debug)]
        pub struct SecretsStoreCreateStoreObjectSystem {
            account_id: ::std::result::Result<i64, ::std::string::String>,
            name: ::std::result::Result<super::SecretsStoreStoreName, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreCreateStoreObjectSystem {
            fn default() -> Self {
                Self {
                    account_id: Err("no value supplied for account_id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl SecretsStoreCreateStoreObjectSystem {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreStoreName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreCreateStoreObjectSystem>
            for super::SecretsStoreCreateStoreObjectSystem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreCreateStoreObjectSystem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreCreateStoreObjectSystem>
            for SecretsStoreCreateStoreObjectSystem
        {
            fn from(value: super::SecretsStoreCreateStoreObjectSystem) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SecretsStoreSystemListDirection {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for SecretsStoreSystemListDirection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for SecretsStoreSystemListDirection {
        type Err = crate::secrets::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreSystemListDirection {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SecretsStoreSystemListDirection {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SecretsStoreSystemListDirection {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }
