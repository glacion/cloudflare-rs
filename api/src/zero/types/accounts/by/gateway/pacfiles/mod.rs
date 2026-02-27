use crate::zero::types::*;

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayPacfilesCreatePacfileBody {
            contents: ::std::result::Result<super::ZeroTrustGatewayContents, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPacfilesComponentsSchemasDescription>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayPacfilesComponentsSchemasName,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayPacfilesCreatePacfileBody {
            fn default() -> Self {
                Self {
                    contents: Err("no value supplied for contents".to_string()),
                    description: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    slug: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayPacfilesCreatePacfileBody {
            pub fn contents<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayContents>,
                T::Error: ::std::fmt::Display,
            {
                self.contents = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for contents: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayPacfilesComponentsSchemasDescription,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayPacfilesComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for slug: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayPacfilesCreatePacfileBody>
            for super::ZeroTrustGatewayPacfilesCreatePacfileBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayPacfilesCreatePacfileBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    contents: value.contents?,
                    description: value.description?,
                    name: value.name?,
                    slug: value.slug?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayPacfilesCreatePacfileBody>
            for ZeroTrustGatewayPacfilesCreatePacfileBody
        {
            fn from(value: super::ZeroTrustGatewayPacfilesCreatePacfileBody) -> Self {
                Self {
                    contents: Ok(value.contents),
                    description: Ok(value.description),
                    name: Ok(value.name),
                    slug: Ok(value.slug),
                }
            }
        }
