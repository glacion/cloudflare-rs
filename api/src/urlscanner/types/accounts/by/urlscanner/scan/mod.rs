use crate::urlscanner::types::*;

        #[derive(Clone, Debug)]
        pub struct UrlscannerCreateScanBody {
            country: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanBodyCountry>,
                ::std::string::String,
            >,
            custom_headers: ::std::result::Result<
                ::std::collections::HashMap<::std::string::String, ::std::string::String>,
                ::std::string::String,
            >,
            screenshots_resolutions: ::std::result::Result<
                ::std::vec::Vec<super::UrlscannerCreateScanBodyScreenshotsResolutionsItem>,
                ::std::string::String,
            >,
            url: ::std::result::Result<::std::string::String, ::std::string::String>,
            visibility: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanBodyVisibility>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UrlscannerCreateScanBody {
            fn default() -> Self {
                Self {
                    country: Ok(Default::default()),
                    custom_headers: Ok(Default::default()),
                    screenshots_resolutions: Ok(Default::default()),
                    url: Err("no value supplied for url".to_string()),
                    visibility: Ok(Default::default()),
                }
            }
        }

        impl UrlscannerCreateScanBody {
            pub fn country<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanBodyCountry>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.country = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for country: {e}"));
                self
            }
            pub fn custom_headers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<::std::string::String, ::std::string::String>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_headers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_headers: {e}")
                });
                self
            }
            pub fn screenshots_resolutions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::UrlscannerCreateScanBodyScreenshotsResolutionsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.screenshots_resolutions = value.try_into().map_err(|e| {
                    format!("error converting supplied value for screenshots_resolutions: {e}")
                });
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
            pub fn visibility<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanBodyVisibility>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.visibility = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for visibility: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UrlscannerCreateScanBody> for super::UrlscannerCreateScanBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UrlscannerCreateScanBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    country: value.country?,
                    custom_headers: value.custom_headers?,
                    screenshots_resolutions: value.screenshots_resolutions?,
                    url: value.url?,
                    visibility: value.visibility?,
                })
            }
        }

        impl ::std::convert::From<super::UrlscannerCreateScanBody> for UrlscannerCreateScanBody {
            fn from(value: super::UrlscannerCreateScanBody) -> Self {
                Self {
                    country: Ok(value.country),
                    custom_headers: Ok(value.custom_headers),
                    screenshots_resolutions: Ok(value.screenshots_resolutions),
                    url: Ok(value.url),
                    visibility: Ok(value.visibility),
                }
            }
        }
