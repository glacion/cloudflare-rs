use crate::members::types::*;

        #[derive(Clone, Debug)]
        pub struct MembersDeleteBody {
            member_id:
                ::std::result::Result<super::OrganizationsApiMemberId, ::std::string::String>,
        }

        impl ::std::default::Default for MembersDeleteBody {
            fn default() -> Self {
                Self {
                    member_id: Err("no value supplied for member_id".to_string()),
                }
            }
        }

        impl MembersDeleteBody {
            pub fn member_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiMemberId>,
                T::Error: ::std::fmt::Display,
            {
                self.member_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for member_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MembersDeleteBody> for super::MembersDeleteBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MembersDeleteBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    member_id: value.member_id?,
                })
            }
        }

        impl ::std::convert::From<super::MembersDeleteBody> for MembersDeleteBody {
            fn from(value: super::MembersDeleteBody) -> Self {
                Self {
                    member_id: Ok(value.member_id),
                }
            }
        }
