use crate::user::types::*;

        #[derive(Clone, Debug)]
        pub struct UserEditUserBody {
            country: ::std::result::Result<
                ::std::option::Option<super::IamCountry>,
                ::std::string::String,
            >,
            first_name: ::std::result::Result<
                ::std::option::Option<super::IamFirstName>,
                ::std::string::String,
            >,
            last_name: ::std::result::Result<
                ::std::option::Option<super::IamLastName>,
                ::std::string::String,
            >,
            telephone: ::std::result::Result<
                ::std::option::Option<super::IamTelephone>,
                ::std::string::String,
            >,
            zipcode: ::std::result::Result<
                ::std::option::Option<super::IamZipcode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UserEditUserBody {
            fn default() -> Self {
                Self {
                    country: Ok(Default::default()),
                    first_name: Ok(Default::default()),
                    last_name: Ok(Default::default()),
                    telephone: Ok(Default::default()),
                    zipcode: Ok(Default::default()),
                }
            }
        }

        impl UserEditUserBody {
            pub fn country<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::IamCountry>>,
                T::Error: ::std::fmt::Display,
            {
                self.country = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for country: {e}"));
                self
            }
            pub fn first_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::IamFirstName>>,
                T::Error: ::std::fmt::Display,
            {
                self.first_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for first_name: {e}"));
                self
            }
            pub fn last_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::IamLastName>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_name: {e}"));
                self
            }
            pub fn telephone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::IamTelephone>>,
                T::Error: ::std::fmt::Display,
            {
                self.telephone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for telephone: {e}"));
                self
            }
            pub fn zipcode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::IamZipcode>>,
                T::Error: ::std::fmt::Display,
            {
                self.zipcode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zipcode: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UserEditUserBody> for super::UserEditUserBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserEditUserBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    country: value.country?,
                    first_name: value.first_name?,
                    last_name: value.last_name?,
                    telephone: value.telephone?,
                    zipcode: value.zipcode?,
                })
            }
        }

        impl ::std::convert::From<super::UserEditUserBody> for UserEditUserBody {
            fn from(value: super::UserEditUserBody) -> Self {
                Self {
                    country: Ok(value.country),
                    first_name: Ok(value.first_name),
                    last_name: Ok(value.last_name),
                    telephone: Ok(value.telephone),
                    zipcode: Ok(value.zipcode),
                }
            }
        }

mod invites;
mod organizations;
mod subscriptions;
mod tokens;

pub use invites::*;
pub use organizations::*;
pub use subscriptions::*;
pub use tokens::*;
