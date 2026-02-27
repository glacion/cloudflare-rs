use crate::queues::types::*;

        #[derive(Clone, Debug)]
        pub struct QueuesCreateBody {
            queue_name: ::std::result::Result<super::MqQueueName, ::std::string::String>,
        }

        impl ::std::default::Default for QueuesCreateBody {
            fn default() -> Self {
                Self {
                    queue_name: Err("no value supplied for queue_name".to_string()),
                }
            }
        }

        impl QueuesCreateBody {
            pub fn queue_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MqQueueName>,
                T::Error: ::std::fmt::Display,
            {
                self.queue_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for queue_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<QueuesCreateBody> for super::QueuesCreateBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: QueuesCreateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    queue_name: value.queue_name?,
                })
            }
        }

        impl ::std::convert::From<super::QueuesCreateBody> for QueuesCreateBody {
            fn from(value: super::QueuesCreateBody) -> Self {
                Self {
                    queue_name: Ok(value.queue_name),
                }
            }
        }

mod by;

pub use by::*;
