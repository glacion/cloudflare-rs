use crate::user::types::*;

        #[derive(Clone, Debug)]
        pub struct UserSAccountMembershipsUpdateMembershipBody {
            status: ::std::result::Result<
                super::UserSAccountMembershipsUpdateMembershipBodyStatus,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UserSAccountMembershipsUpdateMembershipBody {
            fn default() -> Self {
                Self {
                    status: Err("no value supplied for status".to_string()),
                }
            }
        }

        impl UserSAccountMembershipsUpdateMembershipBody {
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::UserSAccountMembershipsUpdateMembershipBodyStatus,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UserSAccountMembershipsUpdateMembershipBody>
            for super::UserSAccountMembershipsUpdateMembershipBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserSAccountMembershipsUpdateMembershipBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    status: value.status?,
                })
            }
        }

        impl ::std::convert::From<super::UserSAccountMembershipsUpdateMembershipBody>
            for UserSAccountMembershipsUpdateMembershipBody
        {
            fn from(value: super::UserSAccountMembershipsUpdateMembershipBody) -> Self {
                Self {
                    status: Ok(value.status),
                }
            }
        }
