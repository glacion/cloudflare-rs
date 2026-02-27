use crate::total::types::*;

        #[derive(Clone, Debug)]
        pub struct TotalTlsEnableOrDisableTotalTlsBody {
            certificate_authority: ::std::result::Result<
                ::std::option::Option<
                    super::TlsCertificatesAndHostnamesComponentsSchemasCertificateAuthority,
                >,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                super::TlsCertificatesAndHostnamesComponentsSchemasEnabled,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TotalTlsEnableOrDisableTotalTlsBody {
            fn default() -> Self {
                Self {
                    certificate_authority: Ok(Default::default()),
                    enabled: Err("no value supplied for enabled".to_string()),
                }
            }
        }

        impl TotalTlsEnableOrDisableTotalTlsBody {
            pub fn certificate_authority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::TlsCertificatesAndHostnamesComponentsSchemasCertificateAuthority,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.certificate_authority = value.try_into().map_err(|e| {
                    format!("error converting supplied value for certificate_authority: {e}")
                });
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::TlsCertificatesAndHostnamesComponentsSchemasEnabled,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TotalTlsEnableOrDisableTotalTlsBody>
            for super::TotalTlsEnableOrDisableTotalTlsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TotalTlsEnableOrDisableTotalTlsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    certificate_authority: value.certificate_authority?,
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::TotalTlsEnableOrDisableTotalTlsBody>
            for TotalTlsEnableOrDisableTotalTlsBody
        {
            fn from(value: super::TotalTlsEnableOrDisableTotalTlsBody) -> Self {
                Self {
                    certificate_authority: Ok(value.certificate_authority),
                    enabled: Ok(value.enabled),
                }
            }
        }
