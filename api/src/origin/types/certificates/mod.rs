use crate::origin::types::*;

        #[derive(Clone, Debug)]
        pub struct OriginCaCreateCertificateBody {
            csr:
                ::std::result::Result<super::TlsCertificatesAndHostnamesCsr, ::std::string::String>,
            hostnames: ::std::result::Result<
                super::TlsCertificatesAndHostnamesHostnames,
                ::std::string::String,
            >,
            request_type: ::std::result::Result<
                super::TlsCertificatesAndHostnamesRequestType,
                ::std::string::String,
            >,
            requested_validity: ::std::result::Result<
                ::std::option::Option<super::TlsCertificatesAndHostnamesRequestedValidity>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OriginCaCreateCertificateBody {
            fn default() -> Self {
                Self {
                    csr: Err("no value supplied for csr".to_string()),
                    hostnames: Err("no value supplied for hostnames".to_string()),
                    request_type: Err("no value supplied for request_type".to_string()),
                    requested_validity: Ok(Default::default()),
                }
            }
        }

        impl OriginCaCreateCertificateBody {
            pub fn csr<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TlsCertificatesAndHostnamesCsr>,
                T::Error: ::std::fmt::Display,
            {
                self.csr = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for csr: {e}"));
                self
            }
            pub fn hostnames<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TlsCertificatesAndHostnamesHostnames>,
                T::Error: ::std::fmt::Display,
            {
                self.hostnames = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostnames: {e}"));
                self
            }
            pub fn request_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TlsCertificatesAndHostnamesRequestType>,
                T::Error: ::std::fmt::Display,
            {
                self.request_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for request_type: {e}"));
                self
            }
            pub fn requested_validity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TlsCertificatesAndHostnamesRequestedValidity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_validity = value.try_into().map_err(|e| {
                    format!("error converting supplied value for requested_validity: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<OriginCaCreateCertificateBody>
            for super::OriginCaCreateCertificateBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OriginCaCreateCertificateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    csr: value.csr?,
                    hostnames: value.hostnames?,
                    request_type: value.request_type?,
                    requested_validity: value.requested_validity?,
                })
            }
        }

        impl ::std::convert::From<super::OriginCaCreateCertificateBody> for OriginCaCreateCertificateBody {
            fn from(value: super::OriginCaCreateCertificateBody) -> Self {
                Self {
                    csr: Ok(value.csr),
                    hostnames: Ok(value.hostnames),
                    request_type: Ok(value.request_type),
                    requested_validity: Ok(value.requested_validity),
                }
            }
        }

mod by;

pub use by::*;
