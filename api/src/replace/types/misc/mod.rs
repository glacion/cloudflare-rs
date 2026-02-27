use crate::replace::types::*;

        #[derive(Clone, Debug)]
        pub struct ReplaceMeetingBody {
            ai_config: ::std::result::Result<
                ::std::option::Option<super::RealtimekitAiConfig>,
                ::std::string::String,
            >,
            live_stream_on_start:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            persist_chat: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            record_on_start:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            recording_config: ::std::result::Result<
                ::std::option::Option<super::RealtimekitRecordingConfig>,
                ::std::string::String,
            >,
            session_keep_alive_time_in_secs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            summarize_on_end:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ReplaceMeetingBody {
            fn default() -> Self {
                Self {
                    ai_config: Ok(Default::default()),
                    live_stream_on_start: Ok(Default::default()),
                    persist_chat: Ok(Default::default()),
                    record_on_start: Ok(Default::default()),
                    recording_config: Ok(Default::default()),
                    session_keep_alive_time_in_secs: Ok(Default::default()),
                    summarize_on_end: Ok(Default::default()),
                    title: Ok(Default::default()),
                }
            }
        }

        impl ReplaceMeetingBody {
            pub fn ai_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RealtimekitAiConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.ai_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ai_config: {e}"));
                self
            }
            pub fn live_stream_on_start<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.live_stream_on_start = value.try_into().map_err(|e| {
                    format!("error converting supplied value for live_stream_on_start: {e}")
                });
                self
            }
            pub fn persist_chat<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.persist_chat = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for persist_chat: {e}"));
                self
            }
            pub fn record_on_start<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.record_on_start = value.try_into().map_err(|e| {
                    format!("error converting supplied value for record_on_start: {e}")
                });
                self
            }
            pub fn recording_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RealtimekitRecordingConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.recording_config = value.try_into().map_err(|e| {
                    format!("error converting supplied value for recording_config: {e}")
                });
                self
            }
            pub fn session_keep_alive_time_in_secs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.session_keep_alive_time_in_secs = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for session_keep_alive_time_in_secs: {e}"
                    )
                });
                self
            }
            pub fn summarize_on_end<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.summarize_on_end = value.try_into().map_err(|e| {
                    format!("error converting supplied value for summarize_on_end: {e}")
                });
                self
            }
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for title: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ReplaceMeetingBody> for super::ReplaceMeetingBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ReplaceMeetingBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ai_config: value.ai_config?,
                    live_stream_on_start: value.live_stream_on_start?,
                    persist_chat: value.persist_chat?,
                    record_on_start: value.record_on_start?,
                    recording_config: value.recording_config?,
                    session_keep_alive_time_in_secs: value.session_keep_alive_time_in_secs?,
                    summarize_on_end: value.summarize_on_end?,
                    title: value.title?,
                })
            }
        }

        impl ::std::convert::From<super::ReplaceMeetingBody> for ReplaceMeetingBody {
            fn from(value: super::ReplaceMeetingBody) -> Self {
                Self {
                    ai_config: Ok(value.ai_config),
                    live_stream_on_start: Ok(value.live_stream_on_start),
                    persist_chat: Ok(value.persist_chat),
                    record_on_start: Ok(value.record_on_start),
                    recording_config: Ok(value.recording_config),
                    session_keep_alive_time_in_secs: Ok(value.session_keep_alive_time_in_secs),
                    summarize_on_end: Ok(value.summarize_on_end),
                    title: Ok(value.title),
                }
            }
        }
