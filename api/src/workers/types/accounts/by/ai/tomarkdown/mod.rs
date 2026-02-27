use crate::workers::types::*;

        #[derive(Clone, Debug)]
        pub struct WorkersAiPostToMarkdownBody {
            files: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WorkersAiPostToMarkdownBody {
            fn default() -> Self {
                Self {
                    files: Err("no value supplied for files".to_string()),
                }
            }
        }

        impl WorkersAiPostToMarkdownBody {
            pub fn files<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.files = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for files: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WorkersAiPostToMarkdownBody> for super::WorkersAiPostToMarkdownBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WorkersAiPostToMarkdownBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    files: value.files?,
                })
            }
        }

        impl ::std::convert::From<super::WorkersAiPostToMarkdownBody> for WorkersAiPostToMarkdownBody {
            fn from(value: super::WorkersAiPostToMarkdownBody) -> Self {
                Self {
                    files: Ok(value.files),
                }
            }
        }
