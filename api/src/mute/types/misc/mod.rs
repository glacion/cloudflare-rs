use crate::mute::types::*;

        #[derive(Clone, Debug)]
        pub struct MuteAllParticipantsBody {
            allow_unmute: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MuteAllParticipantsBody {
            fn default() -> Self {
                Self {
                    allow_unmute: Err("no value supplied for allow_unmute".to_string()),
                }
            }
        }

        impl MuteAllParticipantsBody {
            pub fn allow_unmute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.allow_unmute = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allow_unmute: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MuteAllParticipantsBody> for super::MuteAllParticipantsBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MuteAllParticipantsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_unmute: value.allow_unmute?,
                })
            }
        }

        impl ::std::convert::From<super::MuteAllParticipantsBody> for MuteAllParticipantsBody {
            fn from(value: super::MuteAllParticipantsBody) -> Self {
                Self {
                    allow_unmute: Ok(value.allow_unmute),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MuteParticipantsBody {
            custom_participant_ids: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            participant_ids: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MuteParticipantsBody {
            fn default() -> Self {
                Self {
                    custom_participant_ids: Err(
                        "no value supplied for custom_participant_ids".to_string()
                    ),
                    participant_ids: Err("no value supplied for participant_ids".to_string()),
                }
            }
        }

        impl MuteParticipantsBody {
            pub fn custom_participant_ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_participant_ids = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_participant_ids: {e}")
                });
                self
            }
            pub fn participant_ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.participant_ids = value.try_into().map_err(|e| {
                    format!("error converting supplied value for participant_ids: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<MuteParticipantsBody> for super::MuteParticipantsBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MuteParticipantsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    custom_participant_ids: value.custom_participant_ids?,
                    participant_ids: value.participant_ids?,
                })
            }
        }

        impl ::std::convert::From<super::MuteParticipantsBody> for MuteParticipantsBody {
            fn from(value: super::MuteParticipantsBody) -> Self {
                Self {
                    custom_participant_ids: Ok(value.custom_participant_ids),
                    participant_ids: Ok(value.participant_ids),
                }
            }
        }
