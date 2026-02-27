use crate::r2::types::*;

    ///Account ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Account ID.",
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2AccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for R2AccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2AccountIdentifier> for ::std::string::String {
        fn from(value: R2AccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2AccountIdentifier {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2AccountIdentifier {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2AccountIdentifier {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2AccountIdentifier {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2AccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::r2::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2CreateBucketBody {
            location_hint: ::std::result::Result<
                ::std::option::Option<super::R2BucketLocation>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::R2BucketName, ::std::string::String>,
            storage_class: ::std::result::Result<
                ::std::option::Option<super::R2StorageClass>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2CreateBucketBody {
            fn default() -> Self {
                Self {
                    location_hint: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    storage_class: Ok(Default::default()),
                }
            }
        }

        impl R2CreateBucketBody {
            pub fn location_hint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2BucketLocation>>,
                T::Error: ::std::fmt::Display,
            {
                self.location_hint = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for location_hint: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2BucketName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn storage_class<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2StorageClass>>,
                T::Error: ::std::fmt::Display,
            {
                self.storage_class = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for storage_class: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2CreateBucketBody> for super::R2CreateBucketBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2CreateBucketBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    location_hint: value.location_hint?,
                    name: value.name?,
                    storage_class: value.storage_class?,
                })
            }
        }

        impl ::std::convert::From<super::R2CreateBucketBody> for R2CreateBucketBody {
            fn from(value: super::R2CreateBucketBody) -> Self {
                Self {
                    location_hint: Ok(value.location_hint),
                    name: Ok(value.name),
                    storage_class: Ok(value.storage_class),
                }
            }
        }
