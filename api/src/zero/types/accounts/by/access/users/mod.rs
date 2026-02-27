use crate::zero::types::*;

        #[derive(Clone, Debug)]
        pub struct ZeroTrustUsersCreateUserBody {
            email: ::std::result::Result<super::AccessSchemasEmail, ::std::string::String>,
            name: ::std::result::Result<
                ::std::option::Option<super::AccessUsersComponentsSchemasName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustUsersCreateUserBody {
            fn default() -> Self {
                Self {
                    email: Err("no value supplied for email".to_string()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustUsersCreateUserBody {
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AccessSchemasEmail>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for email: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessUsersComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustUsersCreateUserBody> for super::ZeroTrustUsersCreateUserBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustUsersCreateUserBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    email: value.email?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustUsersCreateUserBody> for ZeroTrustUsersCreateUserBody {
            fn from(value: super::ZeroTrustUsersCreateUserBody) -> Self {
                Self {
                    email: Ok(value.email),
                    name: Ok(value.name),
                }
            }
        }
