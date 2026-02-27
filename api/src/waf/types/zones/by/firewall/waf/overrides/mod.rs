use crate::waf::types::*;

        #[derive(Clone, Debug)]
        pub struct WafOverridesCreateAWafOverrideBody {
            urls: ::std::result::Result<super::FirewallUrls, ::std::string::String>,
        }

        impl ::std::default::Default for WafOverridesCreateAWafOverrideBody {
            fn default() -> Self {
                Self {
                    urls: Err("no value supplied for urls".to_string()),
                }
            }
        }

        impl WafOverridesCreateAWafOverrideBody {
            pub fn urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallUrls>,
                T::Error: ::std::fmt::Display,
            {
                self.urls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for urls: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafOverridesCreateAWafOverrideBody>
            for super::WafOverridesCreateAWafOverrideBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafOverridesCreateAWafOverrideBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { urls: value.urls? })
            }
        }

        impl ::std::convert::From<super::WafOverridesCreateAWafOverrideBody>
            for WafOverridesCreateAWafOverrideBody
        {
            fn from(value: super::WafOverridesCreateAWafOverrideBody) -> Self {
                Self {
                    urls: Ok(value.urls),
                }
            }
        }
