use crate::workers::types::*;

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct WorkersIdentifier(::std::string::String);

    impl ::std::ops::Deref for WorkersIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WorkersIdentifier> for ::std::string::String {
        fn from(value: WorkersIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WorkersIdentifier {
        type Err = crate::workers::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::workers::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WorkersIdentifier {
        type Error = crate::workers::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::workers::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WorkersIdentifier {
        type Error = crate::workers::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::workers::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WorkersIdentifier {
        type Error = crate::workers::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::workers::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WorkersIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::workers::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct WorkersRoute {
            id: ::std::result::Result<super::WorkersIdentifier, ::std::string::String>,
            pattern: ::std::result::Result<::std::string::String, ::std::string::String>,
            script: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WorkersRoute {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    pattern: Err("no value supplied for pattern".to_string()),
                    script: Ok(Default::default()),
                }
            }
        }

        impl WorkersRoute {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WorkersIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn pattern<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.pattern = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pattern: {e}"));
                self
            }
            pub fn script<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.script = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for script: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WorkersRoute> for super::WorkersRoute {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WorkersRoute,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    pattern: value.pattern?,
                    script: value.script?,
                })
            }
        }

        impl ::std::convert::From<super::WorkersRoute> for WorkersRoute {
            fn from(value: super::WorkersRoute) -> Self {
                Self {
                    id: Ok(value.id),
                    pattern: Ok(value.pattern),
                    script: Ok(value.script),
                }
            }
        }
