use crate::per::types::*;

        #[derive(Clone, Debug)]
        pub struct PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody {
            config: ::std::result::Result<
                super::TlsCertificatesAndHostnamesConfig,
                ::std::string::String,
            >,
        }

        impl :: std :: default :: Default for PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody { fn default () -> Self { Self { config : Err ("no value supplied for config" . to_string ()) , } } }

        impl PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody {
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TlsCertificatesAndHostnamesConfig>,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
        }

        impl :: std :: convert :: TryFrom < PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody > for super :: PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody { type Error = super :: error :: ConversionError ; fn try_from (value : PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody) -> :: std :: result :: Result < Self , super :: error :: ConversionError > { Ok (Self { config : value . config ? , }) } }

        impl :: std :: convert :: From < super :: PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody > for PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody { fn from (value : super :: PerHostnameAuthenticatedOriginPullEnableOrDisableAHostnameForClientAuthenticationBody) -> Self { Self { config : Ok (value . config) , } } }

        #[derive(Clone, Debug)]
        #[derive(Clone, Debug)]
        pub struct PerHostnameAuthenticatedOriginPullUploadAHostnameClientCertificateBody { certificate : :: std :: result :: Result < super :: TlsCertificatesAndHostnamesHostnameAuthenticatedOriginPullComponentsSchemasCertificate , :: std :: string :: String > , private_key : :: std :: result :: Result < super :: TlsCertificatesAndHostnamesSchemasPrivateKey , :: std :: string :: String > , }

        impl PerHostnameAuthenticatedOriginPullUploadAHostnameClientCertificateBody {
            pub fn certificate < T > (mut self , value : T) -> Self where T : :: std :: convert :: TryInto < super :: TlsCertificatesAndHostnamesHostnameAuthenticatedOriginPullComponentsSchemasCertificate > , T :: Error : :: std :: fmt :: Display ,{
                self.certificate = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for certificate: {e}"));
                self
            }
            pub fn private_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TlsCertificatesAndHostnamesSchemasPrivateKey>,
                T::Error: ::std::fmt::Display,
            {
                self.private_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for private_key: {e}"));
                self
            }
        }

        #[derive(Clone, Debug)]
        pub struct PerHostnameTlsSettingsPutBody {
            value: ::std::result::Result<
                super::TlsCertificatesAndHostnamesValue,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PerHostnameTlsSettingsPutBody {
            fn default() -> Self {
                Self {
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl PerHostnameTlsSettingsPutBody {
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TlsCertificatesAndHostnamesValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PerHostnameTlsSettingsPutBody>
            for super::PerHostnameTlsSettingsPutBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PerHostnameTlsSettingsPutBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::PerHostnameTlsSettingsPutBody> for PerHostnameTlsSettingsPutBody {
            fn from(value: super::PerHostnameTlsSettingsPutBody) -> Self {
                Self {
                    value: Ok(value.value),
                }
            }
        }
