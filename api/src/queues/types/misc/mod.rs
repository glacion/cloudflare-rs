use crate::queues::types::*;

        #[derive(Clone, Debug)]
        pub struct QueuesAckMessagesBody {
            acks: ::std::result::Result<
                ::std::vec::Vec<super::QueuesAckMessagesBodyAcksItem>,
                ::std::string::String,
            >,
            retries: ::std::result::Result<
                ::std::vec::Vec<super::QueuesAckMessagesBodyRetriesItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for QueuesAckMessagesBody {
            fn default() -> Self {
                Self {
                    acks: Ok(Default::default()),
                    retries: Ok(Default::default()),
                }
            }
        }

        impl QueuesAckMessagesBody {
            pub fn acks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::QueuesAckMessagesBodyAcksItem>>,
                T::Error: ::std::fmt::Display,
            {
                self.acks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for acks: {e}"));
                self
            }
            pub fn retries<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::QueuesAckMessagesBodyRetriesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.retries = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for retries: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<QueuesAckMessagesBody> for super::QueuesAckMessagesBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: QueuesAckMessagesBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    acks: value.acks?,
                    retries: value.retries?,
                })
            }
        }

        impl ::std::convert::From<super::QueuesAckMessagesBody> for QueuesAckMessagesBody {
            fn from(value: super::QueuesAckMessagesBody) -> Self {
                Self {
                    acks: Ok(value.acks),
                    retries: Ok(value.retries),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct QueuesAckMessagesBodyAcksItem {
            lease_id: ::std::result::Result<
                ::std::option::Option<super::MqLeaseId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for QueuesAckMessagesBodyAcksItem {
            fn default() -> Self {
                Self {
                    lease_id: Ok(Default::default()),
                }
            }
        }

        impl QueuesAckMessagesBodyAcksItem {
            pub fn lease_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqLeaseId>>,
                T::Error: ::std::fmt::Display,
            {
                self.lease_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for lease_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<QueuesAckMessagesBodyAcksItem>
            for super::QueuesAckMessagesBodyAcksItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: QueuesAckMessagesBodyAcksItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    lease_id: value.lease_id?,
                })
            }
        }

        impl ::std::convert::From<super::QueuesAckMessagesBodyAcksItem> for QueuesAckMessagesBodyAcksItem {
            fn from(value: super::QueuesAckMessagesBodyAcksItem) -> Self {
                Self {
                    lease_id: Ok(value.lease_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct QueuesAckMessagesBodyRetriesItem {
            delay_seconds: ::std::result::Result<
                ::std::option::Option<super::MqRetryDelay>,
                ::std::string::String,
            >,
            lease_id: ::std::result::Result<
                ::std::option::Option<super::MqLeaseId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for QueuesAckMessagesBodyRetriesItem {
            fn default() -> Self {
                Self {
                    delay_seconds: Ok(Default::default()),
                    lease_id: Ok(Default::default()),
                }
            }
        }

        impl QueuesAckMessagesBodyRetriesItem {
            pub fn delay_seconds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqRetryDelay>>,
                T::Error: ::std::fmt::Display,
            {
                self.delay_seconds = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for delay_seconds: {e}"));
                self
            }
            pub fn lease_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqLeaseId>>,
                T::Error: ::std::fmt::Display,
            {
                self.lease_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for lease_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<QueuesAckMessagesBodyRetriesItem>
            for super::QueuesAckMessagesBodyRetriesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: QueuesAckMessagesBodyRetriesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    delay_seconds: value.delay_seconds?,
                    lease_id: value.lease_id?,
                })
            }
        }

        impl ::std::convert::From<super::QueuesAckMessagesBodyRetriesItem>
            for QueuesAckMessagesBodyRetriesItem
        {
            fn from(value: super::QueuesAckMessagesBodyRetriesItem) -> Self {
                Self {
                    delay_seconds: Ok(value.delay_seconds),
                    lease_id: Ok(value.lease_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct QueuesPullMessagesBody {
            batch_size: ::std::result::Result<
                ::std::option::Option<super::MqBatchSize>,
                ::std::string::String,
            >,
            visibility_timeout_ms: ::std::result::Result<
                ::std::option::Option<super::MqVisibilityTimeout>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for QueuesPullMessagesBody {
            fn default() -> Self {
                Self {
                    batch_size: Ok(Default::default()),
                    visibility_timeout_ms: Ok(Default::default()),
                }
            }
        }

        impl QueuesPullMessagesBody {
            pub fn batch_size<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqBatchSize>>,
                T::Error: ::std::fmt::Display,
            {
                self.batch_size = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for batch_size: {e}"));
                self
            }
            pub fn visibility_timeout_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqVisibilityTimeout>>,
                T::Error: ::std::fmt::Display,
            {
                self.visibility_timeout_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for visibility_timeout_ms: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<QueuesPullMessagesBody> for super::QueuesPullMessagesBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: QueuesPullMessagesBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    batch_size: value.batch_size?,
                    visibility_timeout_ms: value.visibility_timeout_ms?,
                })
            }
        }

        impl ::std::convert::From<super::QueuesPullMessagesBody> for QueuesPullMessagesBody {
            fn from(value: super::QueuesPullMessagesBody) -> Self {
                Self {
                    batch_size: Ok(value.batch_size),
                    visibility_timeout_ms: Ok(value.visibility_timeout_ms),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct QueuesPurgeBody {
            delete_messages_permanently:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for QueuesPurgeBody {
            fn default() -> Self {
                Self {
                    delete_messages_permanently: Ok(Default::default()),
                }
            }
        }

        impl QueuesPurgeBody {
            pub fn delete_messages_permanently<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.delete_messages_permanently = value.try_into().map_err(|e| {
                    format!("error converting supplied value for delete_messages_permanently: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<QueuesPurgeBody> for super::QueuesPurgeBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: QueuesPurgeBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    delete_messages_permanently: value.delete_messages_permanently?,
                })
            }
        }

        impl ::std::convert::From<super::QueuesPurgeBody> for QueuesPurgeBody {
            fn from(value: super::QueuesPurgeBody) -> Self {
                Self {
                    delete_messages_permanently: Ok(value.delete_messages_permanently),
                }
            }
        }
