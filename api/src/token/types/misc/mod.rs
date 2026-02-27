use crate::token::types::*;

        #[derive(Clone, Debug)]
        pub struct TokenValidationConfigEditBody {
            description: ::std::result::Result<
                ::std::option::Option<super::ApiShieldDescription>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<super::ApiShieldTitle>,
                ::std::string::String,
            >,
            token_sources: ::std::result::Result<
                ::std::option::Option<super::ApiShieldTokenSources>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TokenValidationConfigEditBody {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    title: Ok(Default::default()),
                    token_sources: Ok(Default::default()),
                }
            }
        }

        impl TokenValidationConfigEditBody {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldTitle>>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for title: {e}"));
                self
            }
            pub fn token_sources<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldTokenSources>>,
                T::Error: ::std::fmt::Display,
            {
                self.token_sources = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for token_sources: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TokenValidationConfigEditBody>
            for super::TokenValidationConfigEditBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TokenValidationConfigEditBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    title: value.title?,
                    token_sources: value.token_sources?,
                })
            }
        }

        impl ::std::convert::From<super::TokenValidationConfigEditBody> for TokenValidationConfigEditBody {
            fn from(value: super::TokenValidationConfigEditBody) -> Self {
                Self {
                    description: Ok(value.description),
                    title: Ok(value.title),
                    token_sources: Ok(value.token_sources),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TokenValidationRulesBulkEditBodyItem {
            action: ::std::result::Result<
                ::std::option::Option<super::ApiShieldAction>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ApiShieldSchemasDescription>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                ::std::option::Option<super::ApiShieldEnabled>,
                ::std::string::String,
            >,
            expression: ::std::result::Result<
                ::std::option::Option<super::ApiShieldExpression>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::uuid::Uuid, ::std::string::String>,
            position: ::std::result::Result<
                ::std::option::Option<super::ApiShieldPosition>,
                ::std::string::String,
            >,
            selector: ::std::result::Result<
                ::std::option::Option<super::ApiShieldSelector>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<super::ApiShieldSchemasTitle>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TokenValidationRulesBulkEditBodyItem {
            fn default() -> Self {
                Self {
                    action: Ok(Default::default()),
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    expression: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    position: Ok(Default::default()),
                    selector: Ok(Default::default()),
                    title: Ok(Default::default()),
                }
            }
        }

        impl TokenValidationRulesBulkEditBodyItem {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldAction>>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ApiShieldSchemasDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn expression<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldExpression>>,
                T::Error: ::std::fmt::Display,
            {
                self.expression = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expression: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::uuid::Uuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn position<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldPosition>>,
                T::Error: ::std::fmt::Display,
            {
                self.position = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for position: {e}"));
                self
            }
            pub fn selector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldSelector>>,
                T::Error: ::std::fmt::Display,
            {
                self.selector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for selector: {e}"));
                self
            }
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ApiShieldSchemasTitle>>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for title: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TokenValidationRulesBulkEditBodyItem>
            for super::TokenValidationRulesBulkEditBodyItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TokenValidationRulesBulkEditBodyItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    description: value.description?,
                    enabled: value.enabled?,
                    expression: value.expression?,
                    id: value.id?,
                    position: value.position?,
                    selector: value.selector?,
                    title: value.title?,
                })
            }
        }

        impl ::std::convert::From<super::TokenValidationRulesBulkEditBodyItem>
            for TokenValidationRulesBulkEditBodyItem
        {
            fn from(value: super::TokenValidationRulesBulkEditBodyItem) -> Self {
                Self {
                    action: Ok(value.action),
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    expression: Ok(value.expression),
                    id: Ok(value.id),
                    position: Ok(value.position),
                    selector: Ok(value.selector),
                    title: Ok(value.title),
                }
            }
        }
