use crate::zero::types::*;

        #[derive(Clone, Debug)]
        pub struct ZeroTrustListsCreateZeroTrustListBody {
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDescription>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayItemsInput>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::ZeroTrustGatewayName, ::std::string::String>,
            type_: ::std::result::Result<super::ZeroTrustGatewaySchemasType, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustListsCreateZeroTrustListBody {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    items: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl ZeroTrustListsCreateZeroTrustListBody {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayItemsInput>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewaySchemasType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustListsCreateZeroTrustListBody>
            for super::ZeroTrustListsCreateZeroTrustListBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustListsCreateZeroTrustListBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    items: value.items?,
                    name: value.name?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustListsCreateZeroTrustListBody>
            for ZeroTrustListsCreateZeroTrustListBody
        {
            fn from(value: super::ZeroTrustListsCreateZeroTrustListBody) -> Self {
                Self {
                    description: Ok(value.description),
                    items: Ok(value.items),
                    name: Ok(value.name),
                    type_: Ok(value.type_),
                }
            }
        }
