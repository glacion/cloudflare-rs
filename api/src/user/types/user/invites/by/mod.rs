use crate::user::types::*;

        #[derive(Clone, Debug)]
        pub struct UserSInvitesRespondToInvitationBody {
            status: ::std::result::Result<
                super::UserSInvitesRespondToInvitationBodyStatus,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UserSInvitesRespondToInvitationBody {
            fn default() -> Self {
                Self {
                    status: Err("no value supplied for status".to_string()),
                }
            }
        }

        impl UserSInvitesRespondToInvitationBody {
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::UserSInvitesRespondToInvitationBodyStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UserSInvitesRespondToInvitationBody>
            for super::UserSInvitesRespondToInvitationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserSInvitesRespondToInvitationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    status: value.status?,
                })
            }
        }

        impl ::std::convert::From<super::UserSInvitesRespondToInvitationBody>
            for UserSInvitesRespondToInvitationBody
        {
            fn from(value: super::UserSInvitesRespondToInvitationBody) -> Self {
                Self {
                    status: Ok(value.status),
                }
            }
        }
