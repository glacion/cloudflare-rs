use crate::pages::types::*;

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
    pub struct PagesIdentifier(::std::string::String);

    impl ::std::ops::Deref for PagesIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<PagesIdentifier> for ::std::string::String {
        fn from(value: PagesIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for PagesIdentifier {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesIdentifier {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesIdentifier {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesIdentifier {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for PagesIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::pages::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesProjectCreateProjectBody {
            build_config: ::std::result::Result<
                ::std::option::Option<super::PagesProjectCreateProjectBodyBuildConfig>,
                ::std::string::String,
            >,
            deployment_configs: ::std::result::Result<
                ::std::option::Option<super::PagesProjectCreateProjectBodyDeploymentConfigs>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            production_branch: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::PagesProjectCreateProjectBodySource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectCreateProjectBody {
            fn default() -> Self {
                Self {
                    build_config: Ok(Default::default()),
                    deployment_configs: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    production_branch: Err("no value supplied for production_branch".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectCreateProjectBody {
            pub fn build_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesProjectCreateProjectBodyBuildConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.build_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_config: {e}"));
                self
            }
            pub fn deployment_configs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesProjectCreateProjectBodyDeploymentConfigs>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.deployment_configs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deployment_configs: {e}")
                });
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
            pub fn production_branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.production_branch = value.try_into().map_err(|e| {
                    format!("error converting supplied value for production_branch: {e}")
                });
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesProjectCreateProjectBodySource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectCreateProjectBody>
            for super::PagesProjectCreateProjectBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectCreateProjectBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    build_config: value.build_config?,
                    deployment_configs: value.deployment_configs?,
                    name: value.name?,
                    production_branch: value.production_branch?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectCreateProjectBody> for PagesProjectCreateProjectBody {
            fn from(value: super::PagesProjectCreateProjectBody) -> Self {
                Self {
                    build_config: Ok(value.build_config),
                    deployment_configs: Ok(value.deployment_configs),
                    name: Ok(value.name),
                    production_branch: Ok(value.production_branch),
                    source: Ok(value.source),
                }
            }
        }
