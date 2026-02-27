use crate::vectorize::types::*;

        #[derive(Clone, Debug)]
        pub struct VectorizeCreateIndexRequest {
            config:
                ::std::result::Result<super::VectorizeIndexConfiguration, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::VectorizeIndexDescription>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::VectorizeIndexName, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeCreateIndexRequest {
            fn default() -> Self {
                Self {
                    config: Err("no value supplied for config".to_string()),
                    description: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl VectorizeCreateIndexRequest {
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexConfiguration>,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeIndexDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeCreateIndexRequest> for super::VectorizeCreateIndexRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeCreateIndexRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    config: value.config?,
                    description: value.description?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeCreateIndexRequest> for VectorizeCreateIndexRequest {
            fn from(value: super::VectorizeCreateIndexRequest) -> Self {
                Self {
                    config: Ok(value.config),
                    description: Ok(value.description),
                    name: Ok(value.name),
                }
            }
        }

    ///Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier",
    ///  "readOnly": true,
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
    pub struct VectorizeIdentifier(::std::string::String);

    impl ::std::ops::Deref for VectorizeIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeIdentifier> for ::std::string::String {
        fn from(value: VectorizeIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for VectorizeIdentifier {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for VectorizeIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::vectorize::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
