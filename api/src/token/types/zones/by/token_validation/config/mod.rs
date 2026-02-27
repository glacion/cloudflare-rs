use crate::token::types::*;

        #[derive(Clone, Debug)]
        pub struct TokenValidationConfigCreateBody {
            credentials: ::std::result::Result<super::ApiShieldCredentials, ::std::string::String>,
            description: ::std::result::Result<super::ApiShieldDescription, ::std::string::String>,
            title: ::std::result::Result<super::ApiShieldTitle, ::std::string::String>,
            token_sources:
                ::std::result::Result<super::ApiShieldTokenSources, ::std::string::String>,
            token_type: ::std::result::Result<super::ApiShieldTokenType, ::std::string::String>,
        }

        impl ::std::default::Default for TokenValidationConfigCreateBody {
            fn default() -> Self {
                Self {
                    credentials: Err("no value supplied for credentials".to_string()),
                    description: Err("no value supplied for description".to_string()),
                    title: Err("no value supplied for title".to_string()),
                    token_sources: Err("no value supplied for token_sources".to_string()),
                    token_type: Err("no value supplied for token_type".to_string()),
                }
            }
        }

        impl TokenValidationConfigCreateBody {
            pub fn credentials<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ApiShieldCredentials>,
                T::Error: ::std::fmt::Display,
            {
                self.credentials = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for credentials: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ApiShieldDescription>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ApiShieldTitle>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for title: {e}"));
                self
            }
            pub fn token_sources<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ApiShieldTokenSources>,
                T::Error: ::std::fmt::Display,
            {
                self.token_sources = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for token_sources: {e}"));
                self
            }
            pub fn token_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ApiShieldTokenType>,
                T::Error: ::std::fmt::Display,
            {
                self.token_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for token_type: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TokenValidationConfigCreateBody>
            for super::TokenValidationConfigCreateBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TokenValidationConfigCreateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    credentials: value.credentials?,
                    description: value.description?,
                    title: value.title?,
                    token_sources: value.token_sources?,
                    token_type: value.token_type?,
                })
            }
        }

        impl ::std::convert::From<super::TokenValidationConfigCreateBody>
            for TokenValidationConfigCreateBody
        {
            fn from(value: super::TokenValidationConfigCreateBody) -> Self {
                Self {
                    credentials: Ok(value.credentials),
                    description: Ok(value.description),
                    title: Ok(value.title),
                    token_sources: Ok(value.token_sources),
                    token_type: Ok(value.token_type),
                }
            }
        }
