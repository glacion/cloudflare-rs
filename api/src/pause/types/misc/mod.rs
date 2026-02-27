use crate::pause::types::*;

    ///`PauseResumeStopRecordingAppId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32,
    ///  "pattern": "^[a-f0-9]{32}$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct PauseResumeStopRecordingAppId(::std::string::String);

    impl ::std::ops::Deref for PauseResumeStopRecordingAppId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<PauseResumeStopRecordingAppId> for ::std::string::String {
        fn from(value: PauseResumeStopRecordingAppId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for PauseResumeStopRecordingAppId {
        type Err = crate::pause::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-f0-9]{32}$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-f0-9]{32}$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for PauseResumeStopRecordingAppId {
        type Error = crate::pause::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PauseResumeStopRecordingAppId {
        type Error = crate::pause::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PauseResumeStopRecordingAppId {
        type Error = crate::pause::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for PauseResumeStopRecordingAppId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::pause::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct PauseResumeStopRecordingBody {
            action: ::std::result::Result<
                super::PauseResumeStopRecordingBodyAction,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PauseResumeStopRecordingBody {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                }
            }
        }

        impl PauseResumeStopRecordingBody {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PauseResumeStopRecordingBodyAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PauseResumeStopRecordingBody> for super::PauseResumeStopRecordingBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PauseResumeStopRecordingBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                })
            }
        }

        impl ::std::convert::From<super::PauseResumeStopRecordingBody> for PauseResumeStopRecordingBody {
            fn from(value: super::PauseResumeStopRecordingBody) -> Self {
                Self {
                    action: Ok(value.action),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PauseResumeStopRecordingBodyAction {
        #[serde(rename = "stop")]
        Stop,
        #[serde(rename = "pause")]
        Pause,
        #[serde(rename = "resume")]
        Resume,
    }

    impl ::std::fmt::Display for PauseResumeStopRecordingBodyAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Stop => f.write_str("stop"),
                Self::Pause => f.write_str("pause"),
                Self::Resume => f.write_str("resume"),
            }
        }
    }

    impl ::std::str::FromStr for PauseResumeStopRecordingBodyAction {
        type Err = crate::pause::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            match value {
                "stop" => Ok(Self::Stop),
                "pause" => Ok(Self::Pause),
                "resume" => Ok(Self::Resume),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PauseResumeStopRecordingBodyAction {
        type Error = crate::pause::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PauseResumeStopRecordingBodyAction {
        type Error = crate::pause::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PauseResumeStopRecordingBodyAction {
        type Error = crate::pause::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pause::types::error::ConversionError> {
            value.parse()
        }
    }
