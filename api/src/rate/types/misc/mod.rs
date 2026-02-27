use crate::rate::types::*;

        #[derive(Clone, Debug)]
        pub struct RateLimitsForAZoneUpdateARateLimitBody {
            action: ::std::result::Result<super::FirewallAction, ::std::string::String>,
            match_: ::std::result::Result<super::FirewallMatch, ::std::string::String>,
            period: ::std::result::Result<super::FirewallPeriod, ::std::string::String>,
            threshold: ::std::result::Result<super::FirewallThreshold, ::std::string::String>,
        }

        impl ::std::default::Default for RateLimitsForAZoneUpdateARateLimitBody {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                    match_: Err("no value supplied for match_".to_string()),
                    period: Err("no value supplied for period".to_string()),
                    threshold: Err("no value supplied for threshold".to_string()),
                }
            }
        }

        impl RateLimitsForAZoneUpdateARateLimitBody {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn match_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallMatch>,
                T::Error: ::std::fmt::Display,
            {
                self.match_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for match_: {e}"));
                self
            }
            pub fn period<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallPeriod>,
                T::Error: ::std::fmt::Display,
            {
                self.period = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for period: {e}"));
                self
            }
            pub fn threshold<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallThreshold>,
                T::Error: ::std::fmt::Display,
            {
                self.threshold = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for threshold: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RateLimitsForAZoneUpdateARateLimitBody>
            for super::RateLimitsForAZoneUpdateARateLimitBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RateLimitsForAZoneUpdateARateLimitBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    match_: value.match_?,
                    period: value.period?,
                    threshold: value.threshold?,
                })
            }
        }

        impl ::std::convert::From<super::RateLimitsForAZoneUpdateARateLimitBody>
            for RateLimitsForAZoneUpdateARateLimitBody
        {
            fn from(value: super::RateLimitsForAZoneUpdateARateLimitBody) -> Self {
                Self {
                    action: Ok(value.action),
                    match_: Ok(value.match_),
                    period: Ok(value.period),
                    threshold: Ok(value.threshold),
                }
            }
        }
