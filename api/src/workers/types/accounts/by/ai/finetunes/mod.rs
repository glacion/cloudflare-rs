use crate::workers::types::*;

        #[derive(Clone, Debug)]
        pub struct WorkersAiCreateFinetuneBody {
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            model: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            public: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for WorkersAiCreateFinetuneBody {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    model: Err("no value supplied for model".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    public: Ok(Default::default()),
                }
            }
        }

        impl WorkersAiCreateFinetuneBody {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn model<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.model = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for model: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn public<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.public = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for public: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WorkersAiCreateFinetuneBody> for super::WorkersAiCreateFinetuneBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WorkersAiCreateFinetuneBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    model: value.model?,
                    name: value.name?,
                    public: value.public?,
                })
            }
        }

        impl ::std::convert::From<super::WorkersAiCreateFinetuneBody> for WorkersAiCreateFinetuneBody {
            fn from(value: super::WorkersAiCreateFinetuneBody) -> Self {
                Self {
                    description: Ok(value.description),
                    model: Ok(value.model),
                    name: Ok(value.name),
                    public: Ok(value.public),
                }
            }
        }
