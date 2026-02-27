use crate::zero::types::*;

        #[derive(Clone, Debug)]
        pub struct ZeroTrustAccountsPatchConnectivitySettingsBody {
            icmp_proxy_enabled: ::std::result::Result<
                ::std::option::Option<super::TunnelIcmpProxyEnabled>,
                ::std::string::String,
            >,
            offramp_warp_enabled: ::std::result::Result<
                ::std::option::Option<super::TunnelOfframpWarpEnabled>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustAccountsPatchConnectivitySettingsBody {
            fn default() -> Self {
                Self {
                    icmp_proxy_enabled: Ok(Default::default()),
                    offramp_warp_enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustAccountsPatchConnectivitySettingsBody {
            pub fn icmp_proxy_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIcmpProxyEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.icmp_proxy_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for icmp_proxy_enabled: {e}")
                });
                self
            }
            pub fn offramp_warp_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelOfframpWarpEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.offramp_warp_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for offramp_warp_enabled: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustAccountsPatchConnectivitySettingsBody>
            for super::ZeroTrustAccountsPatchConnectivitySettingsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustAccountsPatchConnectivitySettingsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    icmp_proxy_enabled: value.icmp_proxy_enabled?,
                    offramp_warp_enabled: value.offramp_warp_enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustAccountsPatchConnectivitySettingsBody>
            for ZeroTrustAccountsPatchConnectivitySettingsBody
        {
            fn from(value: super::ZeroTrustAccountsPatchConnectivitySettingsBody) -> Self {
                Self {
                    icmp_proxy_enabled: Ok(value.icmp_proxy_enabled),
                    offramp_warp_enabled: Ok(value.offramp_warp_enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustApplicationsReviewStatusUpdateBody {
            approved_apps:
                ::std::result::Result<super::ZeroTrustGatewayApprovedApps, ::std::string::String>,
            in_review_apps:
                ::std::result::Result<super::ZeroTrustGatewayInReviewApps, ::std::string::String>,
            unapproved_apps:
                ::std::result::Result<super::ZeroTrustGatewayUnapprovedApps, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustApplicationsReviewStatusUpdateBody {
            fn default() -> Self {
                Self {
                    approved_apps: Err("no value supplied for approved_apps".to_string()),
                    in_review_apps: Err("no value supplied for in_review_apps".to_string()),
                    unapproved_apps: Err("no value supplied for unapproved_apps".to_string()),
                }
            }
        }

        impl ZeroTrustApplicationsReviewStatusUpdateBody {
            pub fn approved_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayApprovedApps>,
                T::Error: ::std::fmt::Display,
            {
                self.approved_apps = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for approved_apps: {e}"));
                self
            }
            pub fn in_review_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayInReviewApps>,
                T::Error: ::std::fmt::Display,
            {
                self.in_review_apps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for in_review_apps: {e}")
                });
                self
            }
            pub fn unapproved_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayUnapprovedApps>,
                T::Error: ::std::fmt::Display,
            {
                self.unapproved_apps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for unapproved_apps: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustApplicationsReviewStatusUpdateBody>
            for super::ZeroTrustApplicationsReviewStatusUpdateBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustApplicationsReviewStatusUpdateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    approved_apps: value.approved_apps?,
                    in_review_apps: value.in_review_apps?,
                    unapproved_apps: value.unapproved_apps?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustApplicationsReviewStatusUpdateBody>
            for ZeroTrustApplicationsReviewStatusUpdateBody
        {
            fn from(value: super::ZeroTrustApplicationsReviewStatusUpdateBody) -> Self {
                Self {
                    approved_apps: Ok(value.approved_apps),
                    in_review_apps: Ok(value.in_review_apps),
                    unapproved_apps: Ok(value.unapproved_apps),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayAccountLogOptions {
            log_all: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            log_blocks: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayAccountLogOptions {
            fn default() -> Self {
                Self {
                    log_all: Ok(Default::default()),
                    log_blocks: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayAccountLogOptions {
            pub fn log_all<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.log_all = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for log_all: {e}"));
                self
            }
            pub fn log_blocks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.log_blocks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for log_blocks: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayAccountLogOptions>
            for super::ZeroTrustGatewayAccountLogOptions
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayAccountLogOptions,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    log_all: value.log_all?,
                    log_blocks: value.log_blocks?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayAccountLogOptions>
            for ZeroTrustGatewayAccountLogOptions
        {
            fn from(value: super::ZeroTrustGatewayAccountLogOptions) -> Self {
                Self {
                    log_all: Ok(value.log_all),
                    log_blocks: Ok(value.log_blocks),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayAction {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
        #[serde(rename = "allow")]
        Allow,
        #[serde(rename = "block")]
        Block,
        #[serde(rename = "scan")]
        Scan,
        #[serde(rename = "noscan")]
        Noscan,
        #[serde(rename = "safesearch")]
        Safesearch,
        #[serde(rename = "ytrestricted")]
        Ytrestricted,
        #[serde(rename = "isolate")]
        Isolate,
        #[serde(rename = "noisolate")]
        Noisolate,
        #[serde(rename = "override")]
        Override,
        #[serde(rename = "l4_override")]
        L4Override,
        #[serde(rename = "egress")]
        Egress,
        #[serde(rename = "resolve")]
        Resolve,
        #[serde(rename = "quarantine")]
        Quarantine,
        #[serde(rename = "redirect")]
        Redirect,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
                Self::Allow => f.write_str("allow"),
                Self::Block => f.write_str("block"),
                Self::Scan => f.write_str("scan"),
                Self::Noscan => f.write_str("noscan"),
                Self::Safesearch => f.write_str("safesearch"),
                Self::Ytrestricted => f.write_str("ytrestricted"),
                Self::Isolate => f.write_str("isolate"),
                Self::Noisolate => f.write_str("noisolate"),
                Self::Override => f.write_str("override"),
                Self::L4Override => f.write_str("l4_override"),
                Self::Egress => f.write_str("egress"),
                Self::Resolve => f.write_str("resolve"),
                Self::Quarantine => f.write_str("quarantine"),
                Self::Redirect => f.write_str("redirect"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayAction {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                "allow" => Ok(Self::Allow),
                "block" => Ok(Self::Block),
                "scan" => Ok(Self::Scan),
                "noscan" => Ok(Self::Noscan),
                "safesearch" => Ok(Self::Safesearch),
                "ytrestricted" => Ok(Self::Ytrestricted),
                "isolate" => Ok(Self::Isolate),
                "noisolate" => Ok(Self::Noisolate),
                "override" => Ok(Self::Override),
                "l4_override" => Ok(Self::L4Override),
                "egress" => Ok(Self::Egress),
                "resolve" => Ok(Self::Resolve),
                "quarantine" => Ok(Self::Quarantine),
                "redirect" => Ok(Self::Redirect),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayAction {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZeroTrustGatewayAction {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewayAction {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Specify activity log settings.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify activity log settings.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Specify whether to log activity.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayActivityLogSettings(
        pub ::std::option::Option<ZeroTrustGatewayActivityLogSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayActivityLogSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayActivityLogSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayActivityLogSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayActivityLogSettings>
        for ::std::option::Option<ZeroTrustGatewayActivityLogSettingsInner>
    {
        fn from(value: ZeroTrustGatewayActivityLogSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayActivityLogSettingsInner>>
        for ZeroTrustGatewayActivityLogSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayActivityLogSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayActivityLogSettingsInner {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayActivityLogSettingsInner {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayActivityLogSettingsInner {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayActivityLogSettingsInner>
            for super::ZeroTrustGatewayActivityLogSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayActivityLogSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayActivityLogSettingsInner>
            for ZeroTrustGatewayActivityLogSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayActivityLogSettingsInner) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

    ///Specify anti-virus settings.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify anti-virus settings.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled_download_phase": {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_enabled_download_phase"
    ///    },
    ///    "enabled_upload_phase": {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_enabled_upload_phase"
    ///    },
    ///    "fail_closed": {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_fail_closed"
    ///    },
    ///    "notification_settings": {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_notification_settings"
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayAntiVirusSettings(
        pub ::std::option::Option<ZeroTrustGatewayAntiVirusSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayAntiVirusSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayAntiVirusSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayAntiVirusSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayAntiVirusSettings>
        for ::std::option::Option<ZeroTrustGatewayAntiVirusSettingsInner>
    {
        fn from(value: ZeroTrustGatewayAntiVirusSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayAntiVirusSettingsInner>>
        for ZeroTrustGatewayAntiVirusSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayAntiVirusSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayAntiVirusSettingsInner {
            enabled_download_phase: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEnabledDownloadPhase>,
                ::std::string::String,
            >,
            enabled_upload_phase: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEnabledUploadPhase>,
                ::std::string::String,
            >,
            fail_closed: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayFailClosed>,
                ::std::string::String,
            >,
            notification_settings: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayNotificationSettings>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayAntiVirusSettingsInner {
            fn default() -> Self {
                Self {
                    enabled_download_phase: Ok(Default::default()),
                    enabled_upload_phase: Ok(Default::default()),
                    fail_closed: Ok(Default::default()),
                    notification_settings: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayAntiVirusSettingsInner {
            pub fn enabled_download_phase<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayEnabledDownloadPhase>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.enabled_download_phase = value.try_into().map_err(|e| {
                    format!("error converting supplied value for enabled_download_phase: {e}")
                });
                self
            }
            pub fn enabled_upload_phase<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayEnabledUploadPhase>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.enabled_upload_phase = value.try_into().map_err(|e| {
                    format!("error converting supplied value for enabled_upload_phase: {e}")
                });
                self
            }
            pub fn fail_closed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayFailClosed>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.fail_closed = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fail_closed: {e}"));
                self
            }
            pub fn notification_settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayNotificationSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.notification_settings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for notification_settings: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayAntiVirusSettingsInner>
            for super::ZeroTrustGatewayAntiVirusSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayAntiVirusSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled_download_phase: value.enabled_download_phase?,
                    enabled_upload_phase: value.enabled_upload_phase?,
                    fail_closed: value.fail_closed?,
                    notification_settings: value.notification_settings?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayAntiVirusSettingsInner>
            for ZeroTrustGatewayAntiVirusSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayAntiVirusSettingsInner) -> Self {
                Self {
                    enabled_download_phase: Ok(value.enabled_download_phase),
                    enabled_upload_phase: Ok(value.enabled_upload_phase),
                    fail_closed: Ok(value.fail_closed),
                    notification_settings: Ok(value.notification_settings),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayApiResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayApiResponseCollection>
            for super::ZeroTrustGatewayApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayApiResponseCollection>
            for ZeroTrustGatewayApiResponseCollection
        {
            fn from(value: super::ZeroTrustGatewayApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayApiResponseCommon {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayApiResponseCommon>
            for super::ZeroTrustGatewayApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayApiResponseCommon>
            for ZeroTrustGatewayApiResponseCommon
        {
            fn from(value: super::ZeroTrustGatewayApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayApiResponseCommonFailure {
            errors: ::std::result::Result<
                super::ZeroTrustGatewayApiResponseCommonFailureErrors,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayApiResponseCommonFailureErrors>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<()>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayApiResponseCommonFailure>
            for super::ZeroTrustGatewayApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayApiResponseCommonFailure>
            for ZeroTrustGatewayApiResponseCommonFailure
        {
            fn from(value: super::ZeroTrustGatewayApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub enum ZeroTrustGatewayApiResponseCommonFailureErrors {}

    ///`ZeroTrustGatewayApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    ///`ZeroTrustGatewayApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayApiResponseSingle(pub ZeroTrustGatewayApiResponseCommon);

    impl ::std::ops::Deref for ZeroTrustGatewayApiResponseSingle {
        type Target = ZeroTrustGatewayApiResponseCommon;
        fn deref(&self) -> &ZeroTrustGatewayApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayApiResponseSingle> for ZeroTrustGatewayApiResponseCommon {
        fn from(value: ZeroTrustGatewayApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayApiResponseCommon> for ZeroTrustGatewayApiResponseSingle {
        fn from(value: ZeroTrustGatewayApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///Identify this application. Only one application per ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identify this application. Only one application per
    /// ID.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayAppId(pub i64);

    impl ::std::ops::Deref for ZeroTrustGatewayAppId {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayAppId> for i64 {
        fn from(value: ZeroTrustGatewayAppId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ZeroTrustGatewayAppId {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayAppId {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayAppId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayAppId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayAppId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Identify the type of this application. Multiple applications can share
    /// the same type. Refers to the `id` of a returned application type.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identify the type of this application. Multiple
    /// applications can share the same type. Refers to the `id` of a returned
    /// application type.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayAppTypeId(pub i64);

    impl ::std::ops::Deref for ZeroTrustGatewayAppTypeId {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayAppTypeId> for i64 {
        fn from(value: ZeroTrustGatewayAppTypeId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ZeroTrustGatewayAppTypeId {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayAppTypeId {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayAppTypeId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayAppTypeId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayAppTypeId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ZeroTrustGatewayAppTypes`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_application"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_application_type"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZeroTrustGatewayAppTypes {
        Variant0(ZeroTrustGatewayApplication),
        Variant1(ZeroTrustGatewayApplicationType),
    }

    impl ::std::convert::From<ZeroTrustGatewayApplication> for ZeroTrustGatewayAppTypes {
        fn from(value: ZeroTrustGatewayApplication) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayApplicationType> for ZeroTrustGatewayAppTypes {
        fn from(value: ZeroTrustGatewayApplicationType) -> Self {
            Self::Variant1(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayAppTypesComponentsSchemasResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayAppTypes>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayAppTypesComponentsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayAppTypesComponentsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayAppTypes>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayAppTypesComponentsSchemasResponseCollection>
            for super::ZeroTrustGatewayAppTypesComponentsSchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayAppTypesComponentsSchemasResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayApplication {
            application_type_id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAppTypeId>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayTimestamp>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAppId>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAppTypesComponentsSchemasName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayApplication {
            fn default() -> Self {
                Self {
                    application_type_id: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayApplication {
            pub fn application_type_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayAppTypeId>>,
                T::Error: ::std::fmt::Display,
            {
                self.application_type_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for application_type_id: {e}")
                });
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayAppId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayAppTypesComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayApplication> for super::ZeroTrustGatewayApplication {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayApplication,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    application_type_id: value.application_type_id?,
                    created_at: value.created_at?,
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayApplication> for ZeroTrustGatewayApplication {
            fn from(value: super::ZeroTrustGatewayApplication) -> Self {
                Self {
                    application_type_id: Ok(value.application_type_id),
                    created_at: Ok(value.created_at),
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayApplicationType {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayTimestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAppTypeId>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAppTypesComponentsSchemasName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayApplicationType {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayApplicationType {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayAppTypeId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayAppTypesComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayApplicationType>
            for super::ZeroTrustGatewayApplicationType
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayApplicationType,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    description: value.description?,
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayApplicationType>
            for ZeroTrustGatewayApplicationType
        {
            fn from(value: super::ZeroTrustGatewayApplicationType) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayApplicationsReviewStatusResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<
                    super::ZeroTrustGatewayApplicationsReviewStatusResponseContent,
                >,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayApplicationsReviewStatusResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayApplicationsReviewStatusResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayApplicationsReviewStatusResponseContent,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayApplicationsReviewStatusResponse>
            for super::ZeroTrustGatewayApplicationsReviewStatusResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayApplicationsReviewStatusResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayApplicationsReviewStatusResponse>
            for ZeroTrustGatewayApplicationsReviewStatusResponse
        {
            fn from(value: super::ZeroTrustGatewayApplicationsReviewStatusResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayApplicationsReviewStatusResponseContent {
            approved_apps: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayApprovedApps>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            in_review_apps: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayInReviewApps>,
                ::std::string::String,
            >,
            unapproved_apps: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayUnapprovedApps>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayApplicationsReviewStatusResponseContent {
            fn default() -> Self {
                Self {
                    approved_apps: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    in_review_apps: Ok(Default::default()),
                    unapproved_apps: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayApplicationsReviewStatusResponseContent {
            pub fn approved_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayApprovedApps>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.approved_apps = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for approved_apps: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn in_review_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayInReviewApps>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.in_review_apps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for in_review_apps: {e}")
                });
                self
            }
            pub fn unapproved_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayUnapprovedApps>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.unapproved_apps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for unapproved_apps: {e}")
                });
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayApplicationsReviewStatusResponseContent>
            for super::ZeroTrustGatewayApplicationsReviewStatusResponseContent
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayApplicationsReviewStatusResponseContent,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    approved_apps: value.approved_apps?,
                    created_at: value.created_at?,
                    in_review_apps: value.in_review_apps?,
                    unapproved_apps: value.unapproved_apps?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayApplicationsReviewStatusResponseContent>
            for ZeroTrustGatewayApplicationsReviewStatusResponseContent
        {
            fn from(value: super::ZeroTrustGatewayApplicationsReviewStatusResponseContent) -> Self {
                Self {
                    approved_apps: Ok(value.approved_apps),
                    created_at: Ok(value.created_at),
                    in_review_apps: Ok(value.in_review_apps),
                    unapproved_apps: Ok(value.unapproved_apps),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

    ///Contains the ids of the approved applications.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contains the ids of the approved applications.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "integer"
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayApprovedApps(pub ::std::vec::Vec<i64>);

    impl ::std::ops::Deref for ZeroTrustGatewayApprovedApps {
        type Target = ::std::vec::Vec<i64>;
        fn deref(&self) -> &::std::vec::Vec<i64> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayApprovedApps> for ::std::vec::Vec<i64> {
        fn from(value: ZeroTrustGatewayApprovedApps) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<i64>> for ZeroTrustGatewayApprovedApps {
        fn from(value: ::std::vec::Vec<i64>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayAuditSshSettingsComponentsSchemasSingleResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySettings>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayAuditSshSettingsComponentsSchemasSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayAuditSshSettingsComponentsSchemasSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySettings>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

    ///Identify the seed ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identify the seed ID.",
    ///  "examples": [
    ///    "f174e90a-fafe-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid(::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid>
        for ::std::string::String
    {
        fn from(value: ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zero::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Indicate whether the category is in beta and subject to change.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate whether the category is in beta and subject to
    /// change.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayBeta(pub bool);

    impl ::std::ops::Deref for ZeroTrustGatewayBeta {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayBeta> for bool {
        fn from(value: ZeroTrustGatewayBeta) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZeroTrustGatewayBeta {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayBeta {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayBeta {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayBeta {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayBeta {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Specify block page layout settings.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify block page layout settings.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "background_color": {
    ///      "description": "Specify the block page background color in
    /// `#rrggbb` format when the mode is customized_block_page.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "enabled": {
    ///      "description": "Specify whether to enable the custom block page.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "footer_text": {
    ///      "description": "Specify the block page footer text when the mode is
    /// customized_block_page.",
    ///      "examples": [
    ///        "--footer--"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "header_text": {
    ///      "description": "Specify the block page header text when the mode is
    /// customized_block_page.",
    ///      "examples": [
    ///        "--header--"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "include_context": {
    ///      "description": "Specify whether to append context to target_uri as
    /// query parameters. This applies only when the mode is redirect_uri.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "logo_path": {
    ///      "description": "Specify the full URL to the logo file when the mode
    /// is customized_block_page.",
    ///      "examples": [
    ///        "https://logos.com/a.png"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "mailto_address": {
    ///      "description": "Specify the admin email for users to contact when
    /// the mode is customized_block_page.",
    ///      "examples": [
    ///        "admin@example.com"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "mailto_subject": {
    ///      "description": "Specify the subject line for emails created from
    /// the block page when the mode is customized_block_page.",
    ///      "examples": [
    ///        "Blocked User Inquiry"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "mode": {
    ///      "description": "Specify whether to redirect users to a
    /// Cloudflare-hosted block page or a customer-provided URI.",
    ///      "type": "string",
    ///      "enum": [
    ///        "",
    ///        "customized_block_page",
    ///        "redirect_uri"
    ///      ],
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "optional"
    ///    },
    ///    "name": {
    ///      "description": "Specify the block page title when the mode is
    /// customized_block_page.",
    ///      "examples": [
    ///        "Cloudflare"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "read_only": {
    ///      "description": "Indicate that this setting was shared via the Orgs
    /// API and read only for the current account.",
    ///      "readOnly": true,
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "source_account": {
    ///      "description": "Indicate the account tag of the account that shared
    /// this setting.",
    ///      "readOnly": true,
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "suppress_footer": {
    ///      "description": "Specify whether to suppress detailed information at the bottom of the block page when the mode is customized_block_page.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "target_uri": {
    ///      "description": "Specify the URI to redirect users to when the mode
    /// is redirect_uri.",
    ///      "type": "string",
    ///      "format": "uri",
    ///      "x-auditable": true
    ///    },
    ///    "version": {
    ///      "description": "Indicate the version number of the setting.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayBlockPageSettings(
        pub ::std::option::Option<ZeroTrustGatewayBlockPageSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayBlockPageSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayBlockPageSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayBlockPageSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayBlockPageSettings>
        for ::std::option::Option<ZeroTrustGatewayBlockPageSettingsInner>
    {
        fn from(value: ZeroTrustGatewayBlockPageSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayBlockPageSettingsInner>>
        for ZeroTrustGatewayBlockPageSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayBlockPageSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayBlockPageSettingsInner {
            background_color: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            footer_text: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            header_text: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            include_context:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            logo_path: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            mailto_address: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            mailto_subject: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            mode: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBlockPageSettingsInnerMode>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            read_only: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            source_account: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            suppress_footer:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            target_uri: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            version: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayBlockPageSettingsInner {
            fn default() -> Self {
                Self {
                    background_color: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    footer_text: Ok(Default::default()),
                    header_text: Ok(Default::default()),
                    include_context: Ok(Default::default()),
                    logo_path: Ok(Default::default()),
                    mailto_address: Ok(Default::default()),
                    mailto_subject: Ok(Default::default()),
                    mode: Ok(Default::default()),
                    name: Ok(Default::default()),
                    read_only: Ok(Default::default()),
                    source_account: Ok(Default::default()),
                    suppress_footer: Ok(Default::default()),
                    target_uri: Ok(Default::default()),
                    version: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayBlockPageSettingsInner {
            pub fn background_color<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.background_color = value.try_into().map_err(|e| {
                    format!("error converting supplied value for background_color: {e}")
                });
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn footer_text<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.footer_text = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for footer_text: {e}"));
                self
            }
            pub fn header_text<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.header_text = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for header_text: {e}"));
                self
            }
            pub fn include_context<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.include_context = value.try_into().map_err(|e| {
                    format!("error converting supplied value for include_context: {e}")
                });
                self
            }
            pub fn logo_path<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.logo_path = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for logo_path: {e}"));
                self
            }
            pub fn mailto_address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.mailto_address = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mailto_address: {e}")
                });
                self
            }
            pub fn mailto_subject<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.mailto_subject = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mailto_subject: {e}")
                });
                self
            }
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBlockPageSettingsInnerMode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn read_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.read_only = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for read_only: {e}"));
                self
            }
            pub fn source_account<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.source_account = value.try_into().map_err(|e| {
                    format!("error converting supplied value for source_account: {e}")
                });
                self
            }
            pub fn suppress_footer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.suppress_footer = value.try_into().map_err(|e| {
                    format!("error converting supplied value for suppress_footer: {e}")
                });
                self
            }
            pub fn target_uri<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.target_uri = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target_uri: {e}"));
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for version: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayBlockPageSettingsInner>
            for super::ZeroTrustGatewayBlockPageSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayBlockPageSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    background_color: value.background_color?,
                    enabled: value.enabled?,
                    footer_text: value.footer_text?,
                    header_text: value.header_text?,
                    include_context: value.include_context?,
                    logo_path: value.logo_path?,
                    mailto_address: value.mailto_address?,
                    mailto_subject: value.mailto_subject?,
                    mode: value.mode?,
                    name: value.name?,
                    read_only: value.read_only?,
                    source_account: value.source_account?,
                    suppress_footer: value.suppress_footer?,
                    target_uri: value.target_uri?,
                    version: value.version?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayBlockPageSettingsInner>
            for ZeroTrustGatewayBlockPageSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayBlockPageSettingsInner) -> Self {
                Self {
                    background_color: Ok(value.background_color),
                    enabled: Ok(value.enabled),
                    footer_text: Ok(value.footer_text),
                    header_text: Ok(value.header_text),
                    include_context: Ok(value.include_context),
                    logo_path: Ok(value.logo_path),
                    mailto_address: Ok(value.mailto_address),
                    mailto_subject: Ok(value.mailto_subject),
                    mode: Ok(value.mode),
                    name: Ok(value.name),
                    read_only: Ok(value.read_only),
                    source_account: Ok(value.source_account),
                    suppress_footer: Ok(value.suppress_footer),
                    target_uri: Ok(value.target_uri),
                    version: Ok(value.version),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayBlockPageSettingsInnerMode {
        #[serde(rename = "")]
        X,
        #[serde(rename = "customized_block_page")]
        CustomizedBlockPage,
        #[serde(rename = "redirect_uri")]
        RedirectUri,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayBlockPageSettingsInnerMode {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X => f.write_str(""),
                Self::CustomizedBlockPage => f.write_str("customized_block_page"),
                Self::RedirectUri => f.write_str("redirect_uri"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayBlockPageSettingsInnerMode {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "" => Ok(Self::X),
                "customized_block_page" => Ok(Self::CustomizedBlockPage),
                "redirect_uri" => Ok(Self::RedirectUri),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayBlockPageSettingsInnerMode {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewayBlockPageSettingsInnerMode {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Specify the DLP inspection mode.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the DLP inspection mode.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "inspection_mode": {
    ///      "description": "Specify the inspection mode as either `deep` or
    /// `shallow`.",
    ///      "examples": [
    ///        "deep"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "deep",
    ///        "shallow"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayBodyScanningSettings(
        pub ::std::option::Option<ZeroTrustGatewayBodyScanningSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayBodyScanningSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayBodyScanningSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayBodyScanningSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayBodyScanningSettings>
        for ::std::option::Option<ZeroTrustGatewayBodyScanningSettingsInner>
    {
        fn from(value: ZeroTrustGatewayBodyScanningSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayBodyScanningSettingsInner>>
        for ZeroTrustGatewayBodyScanningSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayBodyScanningSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayBodyScanningSettingsInner {
            inspection_mode: ::std::result::Result<
                ::std::option::Option<
                    super::ZeroTrustGatewayBodyScanningSettingsInnerInspectionMode,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayBodyScanningSettingsInner {
            fn default() -> Self {
                Self {
                    inspection_mode: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayBodyScanningSettingsInner {
            pub fn inspection_mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayBodyScanningSettingsInnerInspectionMode,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.inspection_mode = value.try_into().map_err(|e| {
                    format!("error converting supplied value for inspection_mode: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayBodyScanningSettingsInner>
            for super::ZeroTrustGatewayBodyScanningSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayBodyScanningSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    inspection_mode: value.inspection_mode?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayBodyScanningSettingsInner>
            for ZeroTrustGatewayBodyScanningSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayBodyScanningSettingsInner) -> Self {
                Self {
                    inspection_mode: Ok(value.inspection_mode),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayBodyScanningSettingsInnerInspectionMode {
        #[serde(rename = "deep")]
        Deep,
        #[serde(rename = "shallow")]
        Shallow,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayBodyScanningSettingsInnerInspectionMode {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Deep => f.write_str("deep"),
                Self::Shallow => f.write_str("shallow"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayBodyScanningSettingsInnerInspectionMode {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "deep" => Ok(Self::Deep),
                "shallow" => Ok(Self::Shallow),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayBodyScanningSettingsInnerInspectionMode {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Specify Clientless Browser Isolation settings.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify Clientless Browser Isolation settings.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "non_identity_enabled": {
    ///      "description": "Specify whether to enable non-identity onramp
    /// support for Browser Isolation.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "url_browser_isolation_enabled": {
    ///      "description": "Specify whether to enable Clientless Browser
    /// Isolation.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayBrowserIsolationSettings(
        pub ::std::option::Option<ZeroTrustGatewayBrowserIsolationSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayBrowserIsolationSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayBrowserIsolationSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayBrowserIsolationSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayBrowserIsolationSettings>
        for ::std::option::Option<ZeroTrustGatewayBrowserIsolationSettingsInner>
    {
        fn from(value: ZeroTrustGatewayBrowserIsolationSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayBrowserIsolationSettingsInner>>
        for ZeroTrustGatewayBrowserIsolationSettings
    {
        fn from(
            value: ::std::option::Option<ZeroTrustGatewayBrowserIsolationSettingsInner>,
        ) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayBrowserIsolationSettingsInner {
            non_identity_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            url_browser_isolation_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayBrowserIsolationSettingsInner {
            fn default() -> Self {
                Self {
                    non_identity_enabled: Ok(Default::default()),
                    url_browser_isolation_enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayBrowserIsolationSettingsInner {
            pub fn non_identity_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.non_identity_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for non_identity_enabled: {e}")
                });
                self
            }
            pub fn url_browser_isolation_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.url_browser_isolation_enabled = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for url_browser_isolation_enabled: {e}"
                    )
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayBrowserIsolationSettingsInner>
            for super::ZeroTrustGatewayBrowserIsolationSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayBrowserIsolationSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    non_identity_enabled: value.non_identity_enabled?,
                    url_browser_isolation_enabled: value.url_browser_isolation_enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayBrowserIsolationSettingsInner>
            for ZeroTrustGatewayBrowserIsolationSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayBrowserIsolationSettingsInner) -> Self {
                Self {
                    non_identity_enabled: Ok(value.non_identity_enabled),
                    url_browser_isolation_enabled: Ok(value.url_browser_isolation_enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayCategories {
            beta: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBeta>,
                ::std::string::String,
            >,
            class: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayClass>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayId>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCategoriesComponentsSchemasName>,
                ::std::string::String,
            >,
            subcategories: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewaySubcategory>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayCategories {
            fn default() -> Self {
                Self {
                    beta: Ok(Default::default()),
                    class: Ok(Default::default()),
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    subcategories: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayCategories {
            pub fn beta<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayBeta>>,
                T::Error: ::std::fmt::Display,
            {
                self.beta = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for beta: {e}"));
                self
            }
            pub fn class<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayClass>>,
                T::Error: ::std::fmt::Display,
            {
                self.class = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for class: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCategoriesComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn subcategories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewaySubcategory>>,
                T::Error: ::std::fmt::Display,
            {
                self.subcategories = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subcategories: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayCategories> for super::ZeroTrustGatewayCategories {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayCategories,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    beta: value.beta?,
                    class: value.class?,
                    description: value.description?,
                    id: value.id?,
                    name: value.name?,
                    subcategories: value.subcategories?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayCategories> for ZeroTrustGatewayCategories {
            fn from(value: super::ZeroTrustGatewayCategories) -> Self {
                Self {
                    beta: Ok(value.beta),
                    class: Ok(value.class),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    subcategories: Ok(value.subcategories),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayCategoriesComponentsSchemasName(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayCategoriesComponentsSchemasName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayCategoriesComponentsSchemasName>
        for ::std::string::String
    {
        fn from(value: ZeroTrustGatewayCategoriesComponentsSchemasName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayCategoriesComponentsSchemasName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayCategoriesComponentsSchemasName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayCategoriesComponentsSchemasResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayCategories>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayCategoriesComponentsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayCategoriesComponentsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayCategories>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayCategoriesComponentsSchemasResponseCollection>
            for super::ZeroTrustGatewayCategoriesComponentsSchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayCategoriesComponentsSchemasResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

    ///Specify certificate settings for Gateway TLS interception. If unset, the
    /// Cloudflare Root CA handles interception.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify certificate settings for Gateway TLS interception. If unset, the Cloudflare Root CA handles interception.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "required": [
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "Specify the UUID of the certificate used for interception. Ensure the certificate is available at the edge(previously called 'active'). A nil UUID directs Cloudflare to use the Root CA.",
    ///      "examples": [
    ///        "d1b364c5-1311-466e-a194-f0e943e0799f"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayCertificateSettings(
        pub ::std::option::Option<ZeroTrustGatewayCertificateSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayCertificateSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayCertificateSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayCertificateSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayCertificateSettings>
        for ::std::option::Option<ZeroTrustGatewayCertificateSettingsInner>
    {
        fn from(value: ZeroTrustGatewayCertificateSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayCertificateSettingsInner>>
        for ZeroTrustGatewayCertificateSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayCertificateSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayCertificateSettingsInner {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayCertificateSettingsInner {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayCertificateSettingsInner {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayCertificateSettingsInner>
            for super::ZeroTrustGatewayCertificateSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayCertificateSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayCertificateSettingsInner>
            for ZeroTrustGatewayCertificateSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayCertificateSettingsInner) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayCertificates {
            binding_status: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBindingStatus>,
                ::std::string::String,
            >,
            certificate: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            expires_on: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            fingerprint: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayUuid>,
                ::std::string::String,
            >,
            in_use: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            issuer_org: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            issuer_raw: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayType>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            uploaded_on: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayCertificates {
            fn default() -> Self {
                Self {
                    binding_status: Ok(Default::default()),
                    certificate: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    expires_on: Ok(Default::default()),
                    fingerprint: Ok(Default::default()),
                    id: Ok(Default::default()),
                    in_use: Ok(Default::default()),
                    issuer_org: Ok(Default::default()),
                    issuer_raw: Ok(Default::default()),
                    type_: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                    uploaded_on: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayCertificates {
            pub fn binding_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBindingStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.binding_status = value.try_into().map_err(|e| {
                    format!("error converting supplied value for binding_status: {e}")
                });
                self
            }
            pub fn certificate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.certificate = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for certificate: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn expires_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.expires_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expires_on: {e}"));
                self
            }
            pub fn fingerprint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.fingerprint = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fingerprint: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn in_use<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.in_use = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for in_use: {e}"));
                self
            }
            pub fn issuer_org<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.issuer_org = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for issuer_org: {e}"));
                self
            }
            pub fn issuer_raw<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.issuer_raw = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for issuer_raw: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
            pub fn uploaded_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.uploaded_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for uploaded_on: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayCertificates> for super::ZeroTrustGatewayCertificates {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayCertificates,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    binding_status: value.binding_status?,
                    certificate: value.certificate?,
                    created_at: value.created_at?,
                    expires_on: value.expires_on?,
                    fingerprint: value.fingerprint?,
                    id: value.id?,
                    in_use: value.in_use?,
                    issuer_org: value.issuer_org?,
                    issuer_raw: value.issuer_raw?,
                    type_: value.type_?,
                    updated_at: value.updated_at?,
                    uploaded_on: value.uploaded_on?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayCertificates> for ZeroTrustGatewayCertificates {
            fn from(value: super::ZeroTrustGatewayCertificates) -> Self {
                Self {
                    binding_status: Ok(value.binding_status),
                    certificate: Ok(value.certificate),
                    created_at: Ok(value.created_at),
                    expires_on: Ok(value.expires_on),
                    fingerprint: Ok(value.fingerprint),
                    id: Ok(value.id),
                    in_use: Ok(value.in_use),
                    issuer_org: Ok(value.issuer_org),
                    issuer_raw: Ok(value.issuer_raw),
                    type_: Ok(value.type_),
                    updated_at: Ok(value.updated_at),
                    uploaded_on: Ok(value.uploaded_on),
                }
            }
        }

    ///Specify the Cloudflare account ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the Cloudflare account ID.",
    ///  "examples": [
    ///    "699d98642c564d2e855e9661899b7252"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayCfAccountId(::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayCfAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayCfAccountId> for ::std::string::String {
        fn from(value: ZeroTrustGatewayCfAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayCfAccountId {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayCfAccountId {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZeroTrustGatewayCfAccountId {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewayCfAccountId {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZeroTrustGatewayCfAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zero::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Indicate whether this location is the default location.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate whether this location is the default
    /// location.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayClientDefault(pub bool);

    impl ::std::ops::Deref for ZeroTrustGatewayClientDefault {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayClientDefault> for bool {
        fn from(value: ZeroTrustGatewayClientDefault) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZeroTrustGatewayClientDefault {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayClientDefault {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayClientDefault {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayClientDefault {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayClientDefault {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Provide the identifier string.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Provide the identifier string.",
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
    pub struct ZeroTrustGatewayComponentsSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayComponentsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayComponentsSchemasIdentifier> for ::std::string::String {
        fn from(value: ZeroTrustGatewayComponentsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayComponentsSchemasIdentifier {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayComponentsSchemasIdentifier {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZeroTrustGatewayComponentsSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zero::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayComponentsSchemasResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayLocations>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayComponentsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayComponentsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayLocations>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayComponentsSchemasResponseCollection>
            for super::ZeroTrustGatewayComponentsSchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayComponentsSchemasResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayComponentsSchemasResponseCollection>
            for ZeroTrustGatewayComponentsSchemasResponseCollection
        {
            fn from(value: super::ZeroTrustGatewayComponentsSchemasResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayComponentsSchemasSingleResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRules>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayComponentsSchemasSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayComponentsSchemasSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayRules>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayComponentsSchemasSingleResponse>
            for super::ZeroTrustGatewayComponentsSchemasSingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayComponentsSchemasSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayComponentsSchemasSingleResponse>
            for ZeroTrustGatewayComponentsSchemasSingleResponse
        {
            fn from(value: super::ZeroTrustGatewayComponentsSchemasSingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayComponentsSchemasUuid(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayComponentsSchemasUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayComponentsSchemasUuid> for ::std::string::String {
        fn from(value: ZeroTrustGatewayComponentsSchemasUuid) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewayComponentsSchemasUuid {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayComponentsSchemasUuid {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayComponentsSchemasUuid {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ZeroTrustGatewayCount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate the number of items in the list.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    20
    ///  ],
    ///  "type": "number"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayCount(pub f64);

    impl ::std::ops::Deref for ZeroTrustGatewayCount {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayCount> for f64 {
        fn from(value: ZeroTrustGatewayCount) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for ZeroTrustGatewayCount {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayCount {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayCount {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Specify custom certificate settings for BYO-PKI. This field is
    /// deprecated; use `certificate` instead.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify custom certificate settings for BYO-PKI. This
    /// field is deprecated; use `certificate` instead.",
    ///  "deprecated": true,
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "required": [
    ///    "enabled"
    ///  ],
    ///  "properties": {
    ///    "binding_status": {
    ///      "description": "Indicate the internal certificate status.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "pending_deployment"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "enabled": {
    ///      "description": "Specify whether to enable a custom certificate
    /// authority for signing Gateway traffic.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "id": {
    ///      "description": "Specify the UUID of the certificate (ID from MTLS
    /// certificate store).",
    ///      "examples": [
    ///        "d1b364c5-1311-466e-a194-f0e943e0799f"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "updated_at": {
    ///      "readOnly": true,
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayCustomCertificateSettings(
        pub ::std::option::Option<ZeroTrustGatewayCustomCertificateSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayCustomCertificateSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayCustomCertificateSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayCustomCertificateSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayCustomCertificateSettings>
        for ::std::option::Option<ZeroTrustGatewayCustomCertificateSettingsInner>
    {
        fn from(value: ZeroTrustGatewayCustomCertificateSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayCustomCertificateSettingsInner>>
        for ZeroTrustGatewayCustomCertificateSettings
    {
        fn from(
            value: ::std::option::Option<ZeroTrustGatewayCustomCertificateSettingsInner>,
        ) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayCustomCertificateSettingsInner {
            binding_status: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayCustomCertificateSettingsInner {
            fn default() -> Self {
                Self {
                    binding_status: Ok(Default::default()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    id: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayCustomCertificateSettingsInner {
            pub fn binding_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.binding_status = value.try_into().map_err(|e| {
                    format!("error converting supplied value for binding_status: {e}")
                });
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayCustomCertificateSettingsInner>
            for super::ZeroTrustGatewayCustomCertificateSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayCustomCertificateSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    binding_status: value.binding_status?,
                    enabled: value.enabled?,
                    id: value.id?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayCustomCertificateSettingsInner>
            for ZeroTrustGatewayCustomCertificateSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayCustomCertificateSettingsInner) -> Self {
                Self {
                    binding_status: Ok(value.binding_status),
                    enabled: Ok(value.enabled),
                    id: Ok(value.id),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

    ///Indicate the date of deletion, if any.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate the date of deletion, if any.",
    ///  "readOnly": true,
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayDeletedAt(
        pub ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayDeletedAt {
        type Target = ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>;
        fn deref(&self) -> &::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayDeletedAt>
        for ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>
    {
        fn from(value: ZeroTrustGatewayDeletedAt) -> Self {
            value.0
        }
    }

    ///Specify the UUID of the IPv6 block brought to the gateway so that this
    /// location's IPv6 address is allocated from the Bring Your Own IPv6
    /// (BYOIPv6) block rather than the standard Cloudflare IPv6 block.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the UUID of the IPv6 block brought to the
    /// gateway so that this location's IPv6 address is allocated from the Bring
    /// Your Own IPv6 (BYOIPv6) block rather than the standard Cloudflare IPv6
    /// block.",
    ///  "examples": [
    ///    "b08f7231-d458-495c-98ef-190604c9ee83"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayDnsDestinationIpv6BlockId(
        pub ::std::option::Option<::std::string::String>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayDnsDestinationIpv6BlockId {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayDnsDestinationIpv6BlockId>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: ZeroTrustGatewayDnsDestinationIpv6BlockId) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayDnsResolverSettingsV4 {
            ip: ::std::result::Result<::std::string::String, ::std::string::String>,
            port: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            route_through_private_network:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            vnet_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayDnsResolverSettingsV4 {
            fn default() -> Self {
                Self {
                    ip: Err("no value supplied for ip".to_string()),
                    port: Ok(Default::default()),
                    route_through_private_network: Ok(Default::default()),
                    vnet_id: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayDnsResolverSettingsV4 {
            pub fn ip<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.ip = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip: {e}"));
                self
            }
            pub fn port<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.port = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for port: {e}"));
                self
            }
            pub fn route_through_private_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.route_through_private_network = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for route_through_private_network: {e}"
                    )
                });
                self
            }
            pub fn vnet_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.vnet_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vnet_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayDnsResolverSettingsV4>
            for super::ZeroTrustGatewayDnsResolverSettingsV4
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayDnsResolverSettingsV4,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ip: value.ip?,
                    port: value.port?,
                    route_through_private_network: value.route_through_private_network?,
                    vnet_id: value.vnet_id?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayDnsResolverSettingsV4>
            for ZeroTrustGatewayDnsResolverSettingsV4
        {
            fn from(value: super::ZeroTrustGatewayDnsResolverSettingsV4) -> Self {
                Self {
                    ip: Ok(value.ip),
                    port: Ok(value.port),
                    route_through_private_network: Ok(value.route_through_private_network),
                    vnet_id: Ok(value.vnet_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayDnsResolverSettingsV6 {
            ip: ::std::result::Result<::std::string::String, ::std::string::String>,
            port: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            route_through_private_network:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            vnet_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayDnsResolverSettingsV6 {
            fn default() -> Self {
                Self {
                    ip: Err("no value supplied for ip".to_string()),
                    port: Ok(Default::default()),
                    route_through_private_network: Ok(Default::default()),
                    vnet_id: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayDnsResolverSettingsV6 {
            pub fn ip<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.ip = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip: {e}"));
                self
            }
            pub fn port<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.port = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for port: {e}"));
                self
            }
            pub fn route_through_private_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.route_through_private_network = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for route_through_private_network: {e}"
                    )
                });
                self
            }
            pub fn vnet_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.vnet_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vnet_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayDnsResolverSettingsV6>
            for super::ZeroTrustGatewayDnsResolverSettingsV6
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayDnsResolverSettingsV6,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ip: value.ip?,
                    port: value.port?,
                    route_through_private_network: value.route_through_private_network?,
                    vnet_id: value.vnet_id?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayDnsResolverSettingsV6>
            for ZeroTrustGatewayDnsResolverSettingsV6
        {
            fn from(value: super::ZeroTrustGatewayDnsResolverSettingsV6) -> Self {
                Self {
                    ip: Ok(value.ip),
                    port: Ok(value.port),
                    route_through_private_network: Ok(value.route_through_private_network),
                    vnet_id: Ok(value.vnet_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayDohEndpoint {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            networks: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIpNetworks>,
                ::std::string::String,
            >,
            require_token:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayDohEndpoint {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    networks: Ok(Default::default()),
                    require_token: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayDohEndpoint {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn networks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayIpNetworks>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.networks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for networks: {e}"));
                self
            }
            pub fn require_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.require_token = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for require_token: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayDohEndpoint> for super::ZeroTrustGatewayDohEndpoint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayDohEndpoint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    networks: value.networks?,
                    require_token: value.require_token?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayDohEndpoint> for ZeroTrustGatewayDohEndpoint {
            fn from(value: super::ZeroTrustGatewayDohEndpoint) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    networks: Ok(value.networks),
                    require_token: Ok(value.require_token),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayDotEndpoint {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            networks: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIpNetworks>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayDotEndpoint {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    networks: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayDotEndpoint {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn networks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayIpNetworks>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.networks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for networks: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayDotEndpoint> for super::ZeroTrustGatewayDotEndpoint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayDotEndpoint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    networks: value.networks?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayDotEndpoint> for ZeroTrustGatewayDotEndpoint {
            fn from(value: super::ZeroTrustGatewayDotEndpoint) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    networks: Ok(value.networks),
                }
            }
        }

    ///Indicate whether the location must resolve EDNS queries.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate whether the location must resolve EDNS
    /// queries.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayEcsSupport(pub bool);

    impl ::std::ops::Deref for ZeroTrustGatewayEcsSupport {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayEcsSupport> for bool {
        fn from(value: ZeroTrustGatewayEcsSupport) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZeroTrustGatewayEcsSupport {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayEcsSupport {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayEcsSupport {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayEcsSupport {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayEcsSupport {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayEmptyResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayEmptyResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayEmptyResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayEmptyResponse>
            for super::ZeroTrustGatewayEmptyResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayEmptyResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayEmptyResponse> for ZeroTrustGatewayEmptyResponse {
            fn from(value: super::ZeroTrustGatewayEmptyResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///Specify whether the rule is enabled.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify whether the rule is enabled.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayEnabled(pub bool);

    impl ::std::ops::Deref for ZeroTrustGatewayEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayEnabled> for bool {
        fn from(value: ZeroTrustGatewayEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZeroTrustGatewayEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Specify whether to enable anti-virus scanning on downloads.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify whether to enable anti-virus scanning on
    /// downloads.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": [
    ///    "boolean",
    ///    "null"
    ///  ],
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayEnabledDownloadPhase(pub ::std::option::Option<bool>);

    impl ::std::ops::Deref for ZeroTrustGatewayEnabledDownloadPhase {
        type Target = ::std::option::Option<bool>;
        fn deref(&self) -> &::std::option::Option<bool> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayEnabledDownloadPhase> for ::std::option::Option<bool> {
        fn from(value: ZeroTrustGatewayEnabledDownloadPhase) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<bool>> for ZeroTrustGatewayEnabledDownloadPhase {
        fn from(value: ::std::option::Option<bool>) -> Self {
            Self(value)
        }
    }

    ///Specify whether to enable anti-virus scanning on uploads.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify whether to enable anti-virus scanning on
    /// uploads.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": [
    ///    "boolean",
    ///    "null"
    ///  ],
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayEnabledUploadPhase(pub ::std::option::Option<bool>);

    impl ::std::ops::Deref for ZeroTrustGatewayEnabledUploadPhase {
        type Target = ::std::option::Option<bool>;
        fn deref(&self) -> &::std::option::Option<bool> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayEnabledUploadPhase> for ::std::option::Option<bool> {
        fn from(value: ZeroTrustGatewayEnabledUploadPhase) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<bool>> for ZeroTrustGatewayEnabledUploadPhase {
        fn from(value: ::std::option::Option<bool>) -> Self {
            Self(value)
        }
    }

    ///Configure the destination endpoints for this location.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configure the destination endpoints for this
    /// location.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "required": [
    ///    "doh",
    ///    "dot",
    ///    "ipv4",
    ///    "ipv6"
    ///  ],
    ///  "properties": {
    ///    "doh": {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_doh_endpoint"
    ///    },
    ///    "dot": {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_dot_endpoint"
    ///    },
    ///    "ipv4": {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_ipv4_endpoint"
    ///    },
    ///    "ipv6": {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_ipv6_endpoint"
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayEndpoints(pub ::std::option::Option<ZeroTrustGatewayEndpointsInner>);

    impl ::std::ops::Deref for ZeroTrustGatewayEndpoints {
        type Target = ::std::option::Option<ZeroTrustGatewayEndpointsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayEndpointsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayEndpoints>
        for ::std::option::Option<ZeroTrustGatewayEndpointsInner>
    {
        fn from(value: ZeroTrustGatewayEndpoints) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayEndpointsInner>>
        for ZeroTrustGatewayEndpoints
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayEndpointsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayEndpointsInner {
            doh: ::std::result::Result<super::ZeroTrustGatewayDohEndpoint, ::std::string::String>,
            dot: ::std::result::Result<super::ZeroTrustGatewayDotEndpoint, ::std::string::String>,
            ipv4: ::std::result::Result<super::ZeroTrustGatewayIpv4Endpoint, ::std::string::String>,
            ipv6: ::std::result::Result<super::ZeroTrustGatewayIpv6Endpoint, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayEndpointsInner {
            fn default() -> Self {
                Self {
                    doh: Err("no value supplied for doh".to_string()),
                    dot: Err("no value supplied for dot".to_string()),
                    ipv4: Err("no value supplied for ipv4".to_string()),
                    ipv6: Err("no value supplied for ipv6".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayEndpointsInner {
            pub fn doh<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayDohEndpoint>,
                T::Error: ::std::fmt::Display,
            {
                self.doh = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for doh: {e}"));
                self
            }
            pub fn dot<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayDotEndpoint>,
                T::Error: ::std::fmt::Display,
            {
                self.dot = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dot: {e}"));
                self
            }
            pub fn ipv4<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayIpv4Endpoint>,
                T::Error: ::std::fmt::Display,
            {
                self.ipv4 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ipv4: {e}"));
                self
            }
            pub fn ipv6<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayIpv6Endpoint>,
                T::Error: ::std::fmt::Display,
            {
                self.ipv6 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ipv6: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayEndpointsInner>
            for super::ZeroTrustGatewayEndpointsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayEndpointsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    doh: value.doh?,
                    dot: value.dot?,
                    ipv4: value.ipv4?,
                    ipv6: value.ipv6?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayEndpointsInner>
            for ZeroTrustGatewayEndpointsInner
        {
            fn from(value: super::ZeroTrustGatewayEndpointsInner) -> Self {
                Self {
                    doh: Ok(value.doh),
                    dot: Ok(value.dot),
                    ipv4: Ok(value.ipv4),
                    ipv6: Ok(value.ipv6),
                }
            }
        }

    ///Defines the expiration time stamp and default duration of a DNS policy.
    /// Takes precedence over the policy's `schedule` configuration, if any.
    /// This  does not apply to HTTP or network policies. Settable only for
    /// `dns` rules.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the expiration time stamp and default duration
    /// of a DNS policy. Takes precedence over the policy's `schedule`
    /// configuration, if any. This  does not apply to HTTP or network policies.
    /// Settable only for `dns` rules.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "required": [
    ///    "expires_at"
    ///  ],
    ///  "properties": {
    ///    "duration": {
    ///      "description": "Defines the default duration a policy active in
    /// minutes. Must set in order to use the `reset_expiration` endpoint on
    /// this rule.",
    ///      "examples": [
    ///        10
    ///      ],
    ///      "type": "integer",
    ///      "minimum": 5.0,
    ///      "x-auditable": true
    ///    },
    ///    "expired": {
    ///      "description": "Indicates whether the policy is expired.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "expires_at": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/zero-trust-gateway_timestamp"
    ///        },
    ///        {
    ///          "description": "Show the timestamp when the policy expires and
    /// stops applying.  The value must follow RFC 3339 and include a UTC
    /// offset.  The system accepts non-zero offsets but converts them to the
    /// equivalent UTC+00:00  value and returns timestamps with a trailing Z.
    /// Expiration policies ignore client  timezones and expire globally at the
    /// specified expires_at time.",
    ///          "examples": [
    ///            "2014-01-01T05:20:20Z"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      ]
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayExpiration(
        pub ::std::option::Option<ZeroTrustGatewayExpirationInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayExpiration {
        type Target = ::std::option::Option<ZeroTrustGatewayExpirationInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayExpirationInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayExpiration>
        for ::std::option::Option<ZeroTrustGatewayExpirationInner>
    {
        fn from(value: ZeroTrustGatewayExpiration) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayExpirationInner>>
        for ZeroTrustGatewayExpiration
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayExpirationInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayExpirationInner {
            duration: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            expired: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            expires_at:
                ::std::result::Result<super::ZeroTrustGatewayTimestamp, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayExpirationInner {
            fn default() -> Self {
                Self {
                    duration: Ok(Default::default()),
                    expired: Ok(Default::default()),
                    expires_at: Err("no value supplied for expires_at".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayExpirationInner {
            pub fn duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.duration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for duration: {e}"));
                self
            }
            pub fn expired<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.expired = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expired: {e}"));
                self
            }
            pub fn expires_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayTimestamp>,
                T::Error: ::std::fmt::Display,
            {
                self.expires_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expires_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayExpirationInner>
            for super::ZeroTrustGatewayExpirationInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayExpirationInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    duration: value.duration?,
                    expired: value.expired?,
                    expires_at: value.expires_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayExpirationInner>
            for ZeroTrustGatewayExpirationInner
        {
            fn from(value: super::ZeroTrustGatewayExpirationInner) -> Self {
                Self {
                    duration: Ok(value.duration),
                    expired: Ok(value.expired),
                    expires_at: Ok(value.expires_at),
                }
            }
        }

    ///Configures user email settings for firewall policies. When you enable
    /// this, the system standardizes email addresses in the identity portion of
    /// the rule to match extended email variants in firewall policies. When you
    /// disable this setting, the system matches email addresses exactly as you
    /// provide them. Enable this setting if your email uses `.` or `+`
    /// modifiers.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configures user email settings for firewall policies.
    /// When you enable this, the system standardizes email addresses in the
    /// identity portion of the rule to match extended email variants in
    /// firewall policies. When you disable this setting, the system matches
    /// email addresses exactly as you provide them. Enable this setting if your
    /// email uses `.` or `+` modifiers.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Specify whether to match all variants of user emails (with + or . modifiers) used as criteria in Firewall policies.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "read_only": {
    ///      "description": "Indicate that this setting was shared via the Orgs
    /// API and read only for the current account.",
    ///      "readOnly": true,
    ///      "type": "boolean",
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "optional"
    ///    },
    ///    "source_account": {
    ///      "description": "Indicate the account tag of the account that shared
    /// this setting.",
    ///      "readOnly": true,
    ///      "type": "string",
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "optional"
    ///    },
    ///    "version": {
    ///      "description": "Indicate the version number of the setting.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "optional"
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayExtendedEmailMatching(
        pub ::std::option::Option<ZeroTrustGatewayExtendedEmailMatchingInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayExtendedEmailMatching {
        type Target = ::std::option::Option<ZeroTrustGatewayExtendedEmailMatchingInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayExtendedEmailMatchingInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayExtendedEmailMatching>
        for ::std::option::Option<ZeroTrustGatewayExtendedEmailMatchingInner>
    {
        fn from(value: ZeroTrustGatewayExtendedEmailMatching) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayExtendedEmailMatchingInner>>
        for ZeroTrustGatewayExtendedEmailMatching
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayExtendedEmailMatchingInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayExtendedEmailMatchingInner {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            read_only: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            source_account: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            version: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayExtendedEmailMatchingInner {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    read_only: Ok(Default::default()),
                    source_account: Ok(Default::default()),
                    version: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayExtendedEmailMatchingInner {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn read_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.read_only = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for read_only: {e}"));
                self
            }
            pub fn source_account<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.source_account = value.try_into().map_err(|e| {
                    format!("error converting supplied value for source_account: {e}")
                });
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for version: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayExtendedEmailMatchingInner>
            for super::ZeroTrustGatewayExtendedEmailMatchingInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayExtendedEmailMatchingInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    read_only: value.read_only?,
                    source_account: value.source_account?,
                    version: value.version?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayExtendedEmailMatchingInner>
            for ZeroTrustGatewayExtendedEmailMatchingInner
        {
            fn from(value: super::ZeroTrustGatewayExtendedEmailMatchingInner) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    read_only: Ok(value.read_only),
                    source_account: Ok(value.source_account),
                    version: Ok(value.version),
                }
            }
        }

    ///Specify whether to block requests for unscannable files.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify whether to block requests for unscannable
    /// files.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": [
    ///    "boolean",
    ///    "null"
    ///  ],
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayFailClosed(pub ::std::option::Option<bool>);

    impl ::std::ops::Deref for ZeroTrustGatewayFailClosed {
        type Target = ::std::option::Option<bool>;
        fn deref(&self) -> &::std::option::Option<bool> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayFailClosed> for ::std::option::Option<bool> {
        fn from(value: ZeroTrustGatewayFailClosed) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<bool>> for ZeroTrustGatewayFailClosed {
        fn from(value: ::std::option::Option<bool>) -> Self {
            Self(value)
        }
    }

    ///Specify the protocol or layer to evaluate the traffic, identity, and
    /// device posture expressions. Can only contain a single value.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the protocol or layer to evaluate the traffic,
    /// identity, and device posture expressions. Can only contain a single
    /// value.",
    ///  "examples": [
    ///    [
    ///      "http"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "description": "Specify the protocol or layer to use.",
    ///    "examples": [
    ///      "http"
    ///    ],
    ///    "type": "string",
    ///    "enum": [
    ///      "http",
    ///      "dns",
    ///      "l4",
    ///      "egress",
    ///      "dns_resolver"
    ///    ],
    ///    "x-auditable": true
    ///  },
    ///  "maxItems": 1,
    ///  "minItems": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayFilters(pub [ZeroTrustGatewayFiltersItem; 1usize]);

    impl ::std::ops::Deref for ZeroTrustGatewayFilters {
        type Target = [ZeroTrustGatewayFiltersItem; 1usize];
        fn deref(&self) -> &[ZeroTrustGatewayFiltersItem; 1usize] {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayFilters> for [ZeroTrustGatewayFiltersItem; 1usize] {
        fn from(value: ZeroTrustGatewayFilters) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<[ZeroTrustGatewayFiltersItem; 1usize]> for ZeroTrustGatewayFilters {
        fn from(value: [ZeroTrustGatewayFiltersItem; 1usize]) -> Self {
            Self(value)
        }
    }

    ///Specify FIPS settings.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify FIPS settings.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "tls": {
    ///      "description": "Enforce cipher suites and TLS versions compliant
    /// with FIPS 140-2.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayFipsSettings(
        pub ::std::option::Option<ZeroTrustGatewayFipsSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayFipsSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayFipsSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayFipsSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayFipsSettings>
        for ::std::option::Option<ZeroTrustGatewayFipsSettingsInner>
    {
        fn from(value: ZeroTrustGatewayFipsSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayFipsSettingsInner>>
        for ZeroTrustGatewayFipsSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayFipsSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayFipsSettingsInner {
            tls: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayFipsSettingsInner {
            fn default() -> Self {
                Self {
                    tls: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayFipsSettingsInner {
            pub fn tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tls: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayFipsSettingsInner>
            for super::ZeroTrustGatewayFipsSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayFipsSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { tls: value.tls? })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayFipsSettingsInner>
            for ZeroTrustGatewayFipsSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayFipsSettingsInner) -> Self {
                Self { tls: Ok(value.tls) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccount {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayGatewayAccountResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccount {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccount {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayGatewayAccountResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccount>
            for super::ZeroTrustGatewayGatewayAccount
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccount,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccount>
            for ZeroTrustGatewayGatewayAccount
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccount) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountConfig {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayGatewayAccountConfigResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountConfig {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountConfig {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayGatewayAccountConfigResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountConfig>
            for super::ZeroTrustGatewayGatewayAccountConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountConfig>
            for ZeroTrustGatewayGatewayAccountConfig
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountConfig) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountConfigResult {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            settings: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayGatewayAccountConfigResultSettings>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountConfigResult {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    settings: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountConfigResult {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayGatewayAccountConfigResultSettings,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.settings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for settings: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountConfigResult>
            for super::ZeroTrustGatewayGatewayAccountConfigResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountConfigResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    settings: value.settings?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountConfigResult>
            for ZeroTrustGatewayGatewayAccountConfigResult
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountConfigResult) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    settings: Ok(value.settings),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountConfigResultSettings {
            activity_log: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayActivityLogSettings>,
                ::std::string::String,
            >,
            antivirus: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAntiVirusSettings>,
                ::std::string::String,
            >,
            block_page: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBlockPageSettings>,
                ::std::string::String,
            >,
            body_scanning: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBodyScanningSettings>,
                ::std::string::String,
            >,
            browser_isolation: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBrowserIsolationSettings>,
                ::std::string::String,
            >,
            certificate: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCertificateSettings>,
                ::std::string::String,
            >,
            custom_certificate: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCustomCertificateSettings>,
                ::std::string::String,
            >,
            extended_email_matching: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayExtendedEmailMatching>,
                ::std::string::String,
            >,
            fips: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayFipsSettings>,
                ::std::string::String,
            >,
            host_selector: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayHostSelectorSettings>,
                ::std::string::String,
            >,
            inspection: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayInspectionSettings>,
                ::std::string::String,
            >,
            protocol_detection: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayProtocolDetection>,
                ::std::string::String,
            >,
            sandbox: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySandbox>,
                ::std::string::String,
            >,
            tls_decrypt: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayTlsSettings>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountConfigResultSettings {
            fn default() -> Self {
                Self {
                    activity_log: Ok(Default::default()),
                    antivirus: Ok(Default::default()),
                    block_page: Ok(Default::default()),
                    body_scanning: Ok(Default::default()),
                    browser_isolation: Ok(Default::default()),
                    certificate: Ok(Default::default()),
                    custom_certificate: Ok(Default::default()),
                    extended_email_matching: Ok(Default::default()),
                    fips: Ok(Default::default()),
                    host_selector: Ok(Default::default()),
                    inspection: Ok(Default::default()),
                    protocol_detection: Ok(Default::default()),
                    sandbox: Ok(Default::default()),
                    tls_decrypt: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountConfigResultSettings {
            pub fn activity_log<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayActivityLogSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.activity_log = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activity_log: {e}"));
                self
            }
            pub fn antivirus<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayAntiVirusSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.antivirus = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for antivirus: {e}"));
                self
            }
            pub fn block_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBlockPageSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.block_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for block_page: {e}"));
                self
            }
            pub fn body_scanning<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBodyScanningSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.body_scanning = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for body_scanning: {e}"));
                self
            }
            pub fn browser_isolation<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBrowserIsolationSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.browser_isolation = value.try_into().map_err(|e| {
                    format!("error converting supplied value for browser_isolation: {e}")
                });
                self
            }
            pub fn certificate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCertificateSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.certificate = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for certificate: {e}"));
                self
            }
            pub fn custom_certificate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCustomCertificateSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_certificate = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_certificate: {e}")
                });
                self
            }
            pub fn extended_email_matching<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayExtendedEmailMatching>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.extended_email_matching = value.try_into().map_err(|e| {
                    format!("error converting supplied value for extended_email_matching: {e}")
                });
                self
            }
            pub fn fips<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayFipsSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.fips = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fips: {e}"));
                self
            }
            pub fn host_selector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayHostSelectorSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.host_selector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for host_selector: {e}"));
                self
            }
            pub fn inspection<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayInspectionSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.inspection = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for inspection: {e}"));
                self
            }
            pub fn protocol_detection<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayProtocolDetection>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.protocol_detection = value.try_into().map_err(|e| {
                    format!("error converting supplied value for protocol_detection: {e}")
                });
                self
            }
            pub fn sandbox<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySandbox>>,
                T::Error: ::std::fmt::Display,
            {
                self.sandbox = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sandbox: {e}"));
                self
            }
            pub fn tls_decrypt<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayTlsSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.tls_decrypt = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tls_decrypt: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountConfigResultSettings>
            for super::ZeroTrustGatewayGatewayAccountConfigResultSettings
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountConfigResultSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    activity_log: value.activity_log?,
                    antivirus: value.antivirus?,
                    block_page: value.block_page?,
                    body_scanning: value.body_scanning?,
                    browser_isolation: value.browser_isolation?,
                    certificate: value.certificate?,
                    custom_certificate: value.custom_certificate?,
                    extended_email_matching: value.extended_email_matching?,
                    fips: value.fips?,
                    host_selector: value.host_selector?,
                    inspection: value.inspection?,
                    protocol_detection: value.protocol_detection?,
                    sandbox: value.sandbox?,
                    tls_decrypt: value.tls_decrypt?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountConfigResultSettings>
            for ZeroTrustGatewayGatewayAccountConfigResultSettings
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountConfigResultSettings) -> Self {
                Self {
                    activity_log: Ok(value.activity_log),
                    antivirus: Ok(value.antivirus),
                    block_page: Ok(value.block_page),
                    body_scanning: Ok(value.body_scanning),
                    browser_isolation: Ok(value.browser_isolation),
                    certificate: Ok(value.certificate),
                    custom_certificate: Ok(value.custom_certificate),
                    extended_email_matching: Ok(value.extended_email_matching),
                    fips: Ok(value.fips),
                    host_selector: Ok(value.host_selector),
                    inspection: Ok(value.inspection),
                    protocol_detection: Ok(value.protocol_detection),
                    sandbox: Ok(value.sandbox),
                    tls_decrypt: Ok(value.tls_decrypt),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountLoggingSettings {
            redact_pii: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            settings_by_rule_type: ::std::result::Result<
                ::std::option::Option<
                    super::ZeroTrustGatewayGatewayAccountLoggingSettingsSettingsByRuleType,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountLoggingSettings {
            fn default() -> Self {
                Self {
                    redact_pii: Ok(Default::default()),
                    settings_by_rule_type: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountLoggingSettings {
            pub fn redact_pii<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.redact_pii = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for redact_pii: {e}"));
                self
            }
            pub fn settings_by_rule_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayGatewayAccountLoggingSettingsSettingsByRuleType,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.settings_by_rule_type = value.try_into().map_err(|e| {
                    format!("error converting supplied value for settings_by_rule_type: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountLoggingSettings>
            for super::ZeroTrustGatewayGatewayAccountLoggingSettings
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountLoggingSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    redact_pii: value.redact_pii?,
                    settings_by_rule_type: value.settings_by_rule_type?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountLoggingSettings>
            for ZeroTrustGatewayGatewayAccountLoggingSettings
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountLoggingSettings) -> Self {
                Self {
                    redact_pii: Ok(value.redact_pii),
                    settings_by_rule_type: Ok(value.settings_by_rule_type),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountLoggingSettingsResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayGatewayAccountLoggingSettings>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountLoggingSettingsResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountLoggingSettingsResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayGatewayAccountLoggingSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountLoggingSettingsResponse>
            for super::ZeroTrustGatewayGatewayAccountLoggingSettingsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountLoggingSettingsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountLoggingSettingsResponse>
            for ZeroTrustGatewayGatewayAccountLoggingSettingsResponse
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountLoggingSettingsResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountLoggingSettingsSettingsByRuleType {
            dns: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAccountLogOptions>,
                ::std::string::String,
            >,
            http: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAccountLogOptions>,
                ::std::string::String,
            >,
            l4: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAccountLogOptions>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountLoggingSettingsSettingsByRuleType {
            fn default() -> Self {
                Self {
                    dns: Ok(Default::default()),
                    http: Ok(Default::default()),
                    l4: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountLoggingSettingsSettingsByRuleType {
            pub fn dns<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayAccountLogOptions>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dns = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dns: {e}"));
                self
            }
            pub fn http<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayAccountLogOptions>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.http = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for http: {e}"));
                self
            }
            pub fn l4<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayAccountLogOptions>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.l4 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for l4: {e}"));
                self
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountResult {
            gateway_tag: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayGatewayTag>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCfAccountId>,
                ::std::string::String,
            >,
            provider_name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayProviderName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountResult {
            fn default() -> Self {
                Self {
                    gateway_tag: Ok(Default::default()),
                    id: Ok(Default::default()),
                    provider_name: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountResult {
            pub fn gateway_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayGatewayTag>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.gateway_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for gateway_tag: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCfAccountId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn provider_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayProviderName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountResult>
            for super::ZeroTrustGatewayGatewayAccountResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    gateway_tag: value.gateway_tag?,
                    id: value.id?,
                    provider_name: value.provider_name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountResult>
            for ZeroTrustGatewayGatewayAccountResult
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountResult) -> Self {
                Self {
                    gateway_tag: Ok(value.gateway_tag),
                    id: Ok(value.id),
                    provider_name: Ok(value.provider_name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountSettings {
            settings: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayGatewayAccountSettingsSettings>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountSettings {
            fn default() -> Self {
                Self {
                    settings: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountSettings {
            pub fn settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayGatewayAccountSettingsSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.settings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for settings: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountSettings>
            for super::ZeroTrustGatewayGatewayAccountSettings
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    settings: value.settings?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountSettings>
            for ZeroTrustGatewayGatewayAccountSettings
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountSettings) -> Self {
                Self {
                    settings: Ok(value.settings),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGatewayAccountSettingsSettings {
            activity_log: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayActivityLogSettings>,
                ::std::string::String,
            >,
            antivirus: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAntiVirusSettings>,
                ::std::string::String,
            >,
            block_page: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBlockPageSettings>,
                ::std::string::String,
            >,
            body_scanning: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBodyScanningSettings>,
                ::std::string::String,
            >,
            browser_isolation: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBrowserIsolationSettings>,
                ::std::string::String,
            >,
            certificate: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCertificateSettings>,
                ::std::string::String,
            >,
            custom_certificate: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCustomCertificateSettings>,
                ::std::string::String,
            >,
            extended_email_matching: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayExtendedEmailMatching>,
                ::std::string::String,
            >,
            fips: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayFipsSettings>,
                ::std::string::String,
            >,
            host_selector: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayHostSelectorSettings>,
                ::std::string::String,
            >,
            inspection: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayInspectionSettings>,
                ::std::string::String,
            >,
            protocol_detection: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayProtocolDetection>,
                ::std::string::String,
            >,
            sandbox: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySandbox>,
                ::std::string::String,
            >,
            tls_decrypt: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayTlsSettings>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayGatewayAccountSettingsSettings {
            fn default() -> Self {
                Self {
                    activity_log: Ok(Default::default()),
                    antivirus: Ok(Default::default()),
                    block_page: Ok(Default::default()),
                    body_scanning: Ok(Default::default()),
                    browser_isolation: Ok(Default::default()),
                    certificate: Ok(Default::default()),
                    custom_certificate: Ok(Default::default()),
                    extended_email_matching: Ok(Default::default()),
                    fips: Ok(Default::default()),
                    host_selector: Ok(Default::default()),
                    inspection: Ok(Default::default()),
                    protocol_detection: Ok(Default::default()),
                    sandbox: Ok(Default::default()),
                    tls_decrypt: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGatewayAccountSettingsSettings {
            pub fn activity_log<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayActivityLogSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.activity_log = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activity_log: {e}"));
                self
            }
            pub fn antivirus<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayAntiVirusSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.antivirus = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for antivirus: {e}"));
                self
            }
            pub fn block_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBlockPageSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.block_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for block_page: {e}"));
                self
            }
            pub fn body_scanning<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBodyScanningSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.body_scanning = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for body_scanning: {e}"));
                self
            }
            pub fn browser_isolation<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayBrowserIsolationSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.browser_isolation = value.try_into().map_err(|e| {
                    format!("error converting supplied value for browser_isolation: {e}")
                });
                self
            }
            pub fn certificate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCertificateSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.certificate = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for certificate: {e}"));
                self
            }
            pub fn custom_certificate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCustomCertificateSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_certificate = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_certificate: {e}")
                });
                self
            }
            pub fn extended_email_matching<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayExtendedEmailMatching>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.extended_email_matching = value.try_into().map_err(|e| {
                    format!("error converting supplied value for extended_email_matching: {e}")
                });
                self
            }
            pub fn fips<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayFipsSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.fips = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fips: {e}"));
                self
            }
            pub fn host_selector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayHostSelectorSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.host_selector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for host_selector: {e}"));
                self
            }
            pub fn inspection<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayInspectionSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.inspection = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for inspection: {e}"));
                self
            }
            pub fn protocol_detection<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayProtocolDetection>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.protocol_detection = value.try_into().map_err(|e| {
                    format!("error converting supplied value for protocol_detection: {e}")
                });
                self
            }
            pub fn sandbox<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySandbox>>,
                T::Error: ::std::fmt::Display,
            {
                self.sandbox = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sandbox: {e}"));
                self
            }
            pub fn tls_decrypt<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayTlsSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.tls_decrypt = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tls_decrypt: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGatewayAccountSettingsSettings>
            for super::ZeroTrustGatewayGatewayAccountSettingsSettings
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGatewayAccountSettingsSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    activity_log: value.activity_log?,
                    antivirus: value.antivirus?,
                    block_page: value.block_page?,
                    body_scanning: value.body_scanning?,
                    browser_isolation: value.browser_isolation?,
                    certificate: value.certificate?,
                    custom_certificate: value.custom_certificate?,
                    extended_email_matching: value.extended_email_matching?,
                    fips: value.fips?,
                    host_selector: value.host_selector?,
                    inspection: value.inspection?,
                    protocol_detection: value.protocol_detection?,
                    sandbox: value.sandbox?,
                    tls_decrypt: value.tls_decrypt?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGatewayAccountSettingsSettings>
            for ZeroTrustGatewayGatewayAccountSettingsSettings
        {
            fn from(value: super::ZeroTrustGatewayGatewayAccountSettingsSettings) -> Self {
                Self {
                    activity_log: Ok(value.activity_log),
                    antivirus: Ok(value.antivirus),
                    block_page: Ok(value.block_page),
                    body_scanning: Ok(value.body_scanning),
                    browser_isolation: Ok(value.browser_isolation),
                    certificate: Ok(value.certificate),
                    custom_certificate: Ok(value.custom_certificate),
                    extended_email_matching: Ok(value.extended_email_matching),
                    fips: Ok(value.fips),
                    host_selector: Ok(value.host_selector),
                    inspection: Ok(value.inspection),
                    protocol_detection: Ok(value.protocol_detection),
                    sandbox: Ok(value.sandbox),
                    tls_decrypt: Ok(value.tls_decrypt),
                }
            }
        }

    ///Specify the gateway internal ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the gateway internal ID.",
    ///  "examples": [
    ///    "f174e90afafe4643bbbc4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayGatewayTag(::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayGatewayTag {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayGatewayTag> for ::std::string::String {
        fn from(value: ZeroTrustGatewayGatewayTag) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayGatewayTag {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayGatewayTag {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZeroTrustGatewayGatewayTag {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewayGatewayTag {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZeroTrustGatewayGatewayTag {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zero::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayGenerateCertRequest {
            validity_period_days:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayGenerateCertRequest {
            fn default() -> Self {
                Self {
                    validity_period_days: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayGenerateCertRequest {
            pub fn validity_period_days<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.validity_period_days = value.try_into().map_err(|e| {
                    format!("error converting supplied value for validity_period_days: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayGenerateCertRequest>
            for super::ZeroTrustGatewayGenerateCertRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayGenerateCertRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    validity_period_days: value.validity_period_days?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayGenerateCertRequest>
            for ZeroTrustGatewayGenerateCertRequest
        {
            fn from(value: super::ZeroTrustGatewayGenerateCertRequest) -> Self {
                Self {
                    validity_period_days: Ok(value.validity_period_days),
                }
            }
        }

    ///Enable host selection in egress policies.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Enable host selection in egress policies.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Specify whether to enable filtering via hosts for
    /// egress policies.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayHostSelectorSettings(
        pub ::std::option::Option<ZeroTrustGatewayHostSelectorSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayHostSelectorSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayHostSelectorSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayHostSelectorSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayHostSelectorSettings>
        for ::std::option::Option<ZeroTrustGatewayHostSelectorSettingsInner>
    {
        fn from(value: ZeroTrustGatewayHostSelectorSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayHostSelectorSettingsInner>>
        for ZeroTrustGatewayHostSelectorSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayHostSelectorSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayHostSelectorSettingsInner {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayHostSelectorSettingsInner {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayHostSelectorSettingsInner {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayHostSelectorSettingsInner>
            for super::ZeroTrustGatewayHostSelectorSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayHostSelectorSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayHostSelectorSettingsInner>
            for ZeroTrustGatewayHostSelectorSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayHostSelectorSettingsInner) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

    ///Identify this category. Only one category per ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identify this category. Only one category per ID.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayId(pub i64);

    impl ::std::ops::Deref for ZeroTrustGatewayId {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayId> for i64 {
        fn from(value: ZeroTrustGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ZeroTrustGatewayId {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayId {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayId {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Contains the ids of the applications in review.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contains the ids of the applications in review.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "integer"
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayInReviewApps(pub ::std::vec::Vec<i64>);

    impl ::std::ops::Deref for ZeroTrustGatewayInReviewApps {
        type Target = ::std::vec::Vec<i64>;
        fn deref(&self) -> &::std::vec::Vec<i64> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayInReviewApps> for ::std::vec::Vec<i64> {
        fn from(value: ZeroTrustGatewayInReviewApps) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<i64>> for ZeroTrustGatewayInReviewApps {
        fn from(value: ::std::vec::Vec<i64>) -> Self {
            Self(value)
        }
    }

    ///Define the proxy inspection mode.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Define the proxy inspection mode.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "mode": {
    ///      "description": "Define the proxy inspection mode.   1. static:
    /// Gateway applies static inspection to HTTP on TCP(80). With TLS
    /// decryption on, Gateway inspects HTTPS traffic on TCP(443) and UDP(443).
    /// 2. dynamic: Gateway applies protocol detection to inspect HTTP and HTTPS
    /// traffic on any port. TLS decryption must remain on to inspect HTTPS
    /// traffic.",
    ///      "examples": [
    ///        "static"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "static",
    ///        "dynamic"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayInspectionSettings(
        pub ::std::option::Option<ZeroTrustGatewayInspectionSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayInspectionSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayInspectionSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayInspectionSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayInspectionSettings>
        for ::std::option::Option<ZeroTrustGatewayInspectionSettingsInner>
    {
        fn from(value: ZeroTrustGatewayInspectionSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayInspectionSettingsInner>>
        for ZeroTrustGatewayInspectionSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayInspectionSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayInspectionSettingsInner {
            mode: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayInspectionSettingsInnerMode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayInspectionSettingsInner {
            fn default() -> Self {
                Self {
                    mode: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayInspectionSettingsInner {
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayInspectionSettingsInnerMode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayInspectionSettingsInner>
            for super::ZeroTrustGatewayInspectionSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayInspectionSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { mode: value.mode? })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayInspectionSettingsInner>
            for ZeroTrustGatewayInspectionSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayInspectionSettingsInner) -> Self {
                Self {
                    mode: Ok(value.mode),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayInspectionSettingsInnerMode {
        #[serde(rename = "static")]
        Static,
        #[serde(rename = "dynamic")]
        Dynamic,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayInspectionSettingsInnerMode {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Static => f.write_str("static"),
                Self::Dynamic => f.write_str("dynamic"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayInspectionSettingsInnerMode {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "static" => Ok(Self::Static),
                "dynamic" => Ok(Self::Dynamic),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayInspectionSettingsInnerMode {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayIpNetwork {
            network: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayIpNetwork {
            fn default() -> Self {
                Self {
                    network: Err("no value supplied for network".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayIpNetwork {
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayIpNetwork> for super::ZeroTrustGatewayIpNetwork {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayIpNetwork,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    network: value.network?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayIpNetwork> for ZeroTrustGatewayIpNetwork {
            fn from(value: super::ZeroTrustGatewayIpNetwork) -> Self {
                Self {
                    network: Ok(value.network),
                }
            }
        }

    ///Specify the list of allowed source IP network ranges for this endpoint.
    /// When the list is empty, the endpoint allows all source IPs. The list
    /// takes effect only if the endpoint is enabled for this location.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the list of allowed source IP network ranges
    /// for this endpoint. When the list is empty, the endpoint allows all
    /// source IPs. The list takes effect only if the endpoint is enabled for
    /// this location.",
    ///  "type": [
    ///    "array",
    ///    "null"
    ///  ],
    ///  "items": {
    ///    "$ref": "#/components/schemas/zero-trust-gateway_ip_network"
    ///  },
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayIpNetworks(
        pub ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpNetwork>>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayIpNetworks {
        type Target = ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpNetwork>>;
        fn deref(&self) -> &::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpNetwork>> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayIpNetworks>
        for ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpNetwork>>
    {
        fn from(value: ZeroTrustGatewayIpNetworks) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpNetwork>>>
        for ZeroTrustGatewayIpNetworks
    {
        fn from(value: ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpNetwork>>) -> Self {
            Self(value)
        }
    }

    ///Specify the list of CIDRs to restrict ingress connections.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the list of CIDRs to restrict ingress
    /// connections.",
    ///  "type": "array",
    ///  "items": {
    ///    "description": "Specify an IPv4 or IPv6 CIDR. Limit IPv6 to a maximum
    /// of /109 and IPv4 to a maximum of /25.",
    ///    "examples": [
    ///      "192.0.2.1/32"
    ///    ],
    ///    "type": "string",
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayIps(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for ZeroTrustGatewayIps {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayIps> for ::std::vec::Vec<::std::string::String> {
        fn from(value: ZeroTrustGatewayIps) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for ZeroTrustGatewayIps {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayIpv4Endpoint {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayIpv4Endpoint {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayIpv4Endpoint {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayIpv4Endpoint> for super::ZeroTrustGatewayIpv4Endpoint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayIpv4Endpoint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayIpv4Endpoint> for ZeroTrustGatewayIpv4Endpoint {
            fn from(value: super::ZeroTrustGatewayIpv4Endpoint) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayIpv4Network {
            network: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayIpv4Network {
            fn default() -> Self {
                Self {
                    network: Err("no value supplied for network".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayIpv4Network {
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayIpv4Network> for super::ZeroTrustGatewayIpv4Network {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayIpv4Network,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    network: value.network?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayIpv4Network> for ZeroTrustGatewayIpv4Network {
            fn from(value: super::ZeroTrustGatewayIpv4Network) -> Self {
                Self {
                    network: Ok(value.network),
                }
            }
        }

    ///Specify the list of network ranges from which requests at this location
    /// originate. The list takes effect only if it is non-empty and the IPv4
    /// endpoint is enabled for this location.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the list of network ranges from which requests
    /// at this location originate. The list takes effect only if it is
    /// non-empty and the IPv4 endpoint is enabled for this location.",
    ///  "type": [
    ///    "array",
    ///    "null"
    ///  ],
    ///  "items": {
    ///    "$ref": "#/components/schemas/zero-trust-gateway_ipv4_network"
    ///  },
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayIpv4Networks(
        pub ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv4Network>>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayIpv4Networks {
        type Target = ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv4Network>>;
        fn deref(&self) -> &::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv4Network>> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayIpv4Networks>
        for ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv4Network>>
    {
        fn from(value: ZeroTrustGatewayIpv4Networks) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv4Network>>>
        for ZeroTrustGatewayIpv4Networks
    {
        fn from(
            value: ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv4Network>>,
        ) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayIpv6Endpoint {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            networks: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIpv6Networks>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayIpv6Endpoint {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    networks: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayIpv6Endpoint {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn networks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayIpv6Networks>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.networks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for networks: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayIpv6Endpoint> for super::ZeroTrustGatewayIpv6Endpoint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayIpv6Endpoint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    networks: value.networks?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayIpv6Endpoint> for ZeroTrustGatewayIpv6Endpoint {
            fn from(value: super::ZeroTrustGatewayIpv6Endpoint) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    networks: Ok(value.networks),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayIpv6Network {
            network: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayIpv6Network {
            fn default() -> Self {
                Self {
                    network: Err("no value supplied for network".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayIpv6Network {
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayIpv6Network> for super::ZeroTrustGatewayIpv6Network {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayIpv6Network,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    network: value.network?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayIpv6Network> for ZeroTrustGatewayIpv6Network {
            fn from(value: super::ZeroTrustGatewayIpv6Network) -> Self {
                Self {
                    network: Ok(value.network),
                }
            }
        }

    ///Specify the list of allowed source IPv6 network ranges for this
    /// endpoint. When the list is empty, the endpoint allows all source IPs.
    /// The list takes effect only if the endpoint is enabled for this location.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the list of allowed source IPv6 network ranges
    /// for this endpoint. When the list is empty, the endpoint allows all
    /// source IPs. The list takes effect only if the endpoint is enabled for
    /// this location.",
    ///  "type": [
    ///    "array",
    ///    "null"
    ///  ],
    ///  "items": {
    ///    "$ref": "#/components/schemas/zero-trust-gateway_ipv6_network"
    ///  },
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayIpv6Networks(
        pub ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv6Network>>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayIpv6Networks {
        type Target = ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv6Network>>;
        fn deref(&self) -> &::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv6Network>> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayIpv6Networks>
        for ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv6Network>>
    {
        fn from(value: ZeroTrustGatewayIpv6Networks) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv6Network>>>
        for ZeroTrustGatewayIpv6Networks
    {
        fn from(
            value: ::std::option::Option<::std::vec::Vec<ZeroTrustGatewayIpv6Network>>,
        ) -> Self {
            Self(value)
        }
    }

    ///Provide the list items.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Provide the list items.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "properties": {
    ///      "created_at": {
    ///        "$ref":
    /// "#/components/schemas/zero-trust-gateway_read_only_timestamp"
    ///      },
    ///      "description": {
    ///        "$ref":
    /// "#/components/schemas/zero-trust-gateway_description_item"
    ///      },
    ///      "value": {
    ///        "$ref": "#/components/schemas/zero-trust-gateway_value"
    ///      }
    ///    }
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayItems(pub ::std::vec::Vec<ZeroTrustGatewayItemsItem>);

    impl ::std::ops::Deref for ZeroTrustGatewayItems {
        type Target = ::std::vec::Vec<ZeroTrustGatewayItemsItem>;
        fn deref(&self) -> &::std::vec::Vec<ZeroTrustGatewayItemsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayItems> for ::std::vec::Vec<ZeroTrustGatewayItemsItem> {
        fn from(value: ZeroTrustGatewayItems) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZeroTrustGatewayItemsItem>> for ZeroTrustGatewayItems {
        fn from(value: ::std::vec::Vec<ZeroTrustGatewayItemsItem>) -> Self {
            Self(value)
        }
    }

    ///Add items to the list.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Add items to the list.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "properties": {
    ///      "description": {
    ///        "$ref":
    /// "#/components/schemas/zero-trust-gateway_description_item"
    ///      },
    ///      "value": {
    ///        "$ref": "#/components/schemas/zero-trust-gateway_value"
    ///      }
    ///    }
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayItemsInput(pub ::std::vec::Vec<ZeroTrustGatewayItemsInputItem>);

    impl ::std::ops::Deref for ZeroTrustGatewayItemsInput {
        type Target = ::std::vec::Vec<ZeroTrustGatewayItemsInputItem>;
        fn deref(&self) -> &::std::vec::Vec<ZeroTrustGatewayItemsInputItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayItemsInput>
        for ::std::vec::Vec<ZeroTrustGatewayItemsInputItem>
    {
        fn from(value: ZeroTrustGatewayItemsInput) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZeroTrustGatewayItemsInputItem>>
        for ZeroTrustGatewayItemsInput
    {
        fn from(value: ::std::vec::Vec<ZeroTrustGatewayItemsInputItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayItemsInputItem {
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDescriptionItem>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayItemsInputItem {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayItemsInputItem {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDescriptionItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayItemsInputItem>
            for super::ZeroTrustGatewayItemsInputItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayItemsInputItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayItemsInputItem>
            for ZeroTrustGatewayItemsInputItem
        {
            fn from(value: super::ZeroTrustGatewayItemsInputItem) -> Self {
                Self {
                    description: Ok(value.description),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayItemsItem {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDescriptionItem>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayItemsItem {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    description: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayItemsItem {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDescriptionItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayItemsItem> for super::ZeroTrustGatewayItemsItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayItemsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    description: value.description?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayItemsItem> for ZeroTrustGatewayItemsItem {
            fn from(value: super::ZeroTrustGatewayItemsItem) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    description: Ok(value.description),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayListItemResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayItems>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayListItemResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayListItemResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayItems>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayListItemResponseCollection>
            for super::ZeroTrustGatewayListItemResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayListItemResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayListItemResponseCollection>
            for ZeroTrustGatewayListItemResponseCollection
        {
            fn from(value: super::ZeroTrustGatewayListItemResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayListSingleResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayLists>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayListSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayListSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayLists>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayListSingleResponse>
            for super::ZeroTrustGatewayListSingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayListSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayListSingleResponse>
            for ZeroTrustGatewayListSingleResponse
        {
            fn from(value: super::ZeroTrustGatewayListSingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayLists {
            count: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCount>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasUuid>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayItems>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayName>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasType>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayLists {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    items: Ok(Default::default()),
                    name: Ok(Default::default()),
                    type_: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayLists {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayCount>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayItems>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayLists> for super::ZeroTrustGatewayLists {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayLists,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    created_at: value.created_at?,
                    description: value.description?,
                    id: value.id?,
                    items: value.items?,
                    name: value.name?,
                    type_: value.type_?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayLists> for ZeroTrustGatewayLists {
            fn from(value: super::ZeroTrustGatewayLists) -> Self {
                Self {
                    count: Ok(value.count),
                    created_at: Ok(value.created_at),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    items: Ok(value.items),
                    name: Ok(value.name),
                    type_: Ok(value.type_),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayLocations {
            client_default: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayClientDefault>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            dns_destination_ips_id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpsIdRead>,
                ::std::string::String,
            >,
            dns_destination_ipv6_block_id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpv6BlockId>,
                ::std::string::String,
            >,
            doh_subdomain: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySubdomain>,
                ::std::string::String,
            >,
            ecs_support: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEcsSupport>,
                ::std::string::String,
            >,
            endpoints: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEndpoints>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                ::std::string::String,
            >,
            ip: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIp>,
                ::std::string::String,
            >,
            ipv4_destination: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ipv4_destination_backup: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasName>,
                ::std::string::String,
            >,
            networks: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIpv4Networks>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayLocations {
            fn default() -> Self {
                Self {
                    client_default: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    dns_destination_ips_id: Ok(Default::default()),
                    dns_destination_ipv6_block_id: Ok(Default::default()),
                    doh_subdomain: Ok(Default::default()),
                    ecs_support: Ok(Default::default()),
                    endpoints: Ok(Default::default()),
                    id: Ok(Default::default()),
                    ip: Ok(Default::default()),
                    ipv4_destination: Ok(Default::default()),
                    ipv4_destination_backup: Ok(Default::default()),
                    name: Ok(Default::default()),
                    networks: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayLocations {
            pub fn client_default<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayClientDefault>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.client_default = value.try_into().map_err(|e| {
                    format!("error converting supplied value for client_default: {e}")
                });
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn dns_destination_ips_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpsIdRead>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dns_destination_ips_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for dns_destination_ips_id: {e}")
                });
                self
            }
            pub fn dns_destination_ipv6_block_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpv6BlockId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dns_destination_ipv6_block_id = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for dns_destination_ipv6_block_id: {e}"
                    )
                });
                self
            }
            pub fn doh_subdomain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySubdomain>>,
                T::Error: ::std::fmt::Display,
            {
                self.doh_subdomain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for doh_subdomain: {e}"));
                self
            }
            pub fn ecs_support<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayEcsSupport>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ecs_support = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ecs_support: {e}"));
                self
            }
            pub fn endpoints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayEndpoints>>,
                T::Error: ::std::fmt::Display,
            {
                self.endpoints = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for endpoints: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn ip<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayIp>>,
                T::Error: ::std::fmt::Display,
            {
                self.ip = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip: {e}"));
                self
            }
            pub fn ipv4_destination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ipv4_destination = value.try_into().map_err(|e| {
                    format!("error converting supplied value for ipv4_destination: {e}")
                });
                self
            }
            pub fn ipv4_destination_backup<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ipv4_destination_backup = value.try_into().map_err(|e| {
                    format!("error converting supplied value for ipv4_destination_backup: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn networks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayIpv4Networks>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.networks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for networks: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayLocations> for super::ZeroTrustGatewayLocations {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayLocations,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    client_default: value.client_default?,
                    created_at: value.created_at?,
                    dns_destination_ips_id: value.dns_destination_ips_id?,
                    dns_destination_ipv6_block_id: value.dns_destination_ipv6_block_id?,
                    doh_subdomain: value.doh_subdomain?,
                    ecs_support: value.ecs_support?,
                    endpoints: value.endpoints?,
                    id: value.id?,
                    ip: value.ip?,
                    ipv4_destination: value.ipv4_destination?,
                    ipv4_destination_backup: value.ipv4_destination_backup?,
                    name: value.name?,
                    networks: value.networks?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayLocations> for ZeroTrustGatewayLocations {
            fn from(value: super::ZeroTrustGatewayLocations) -> Self {
                Self {
                    client_default: Ok(value.client_default),
                    created_at: Ok(value.created_at),
                    dns_destination_ips_id: Ok(value.dns_destination_ips_id),
                    dns_destination_ipv6_block_id: Ok(value.dns_destination_ipv6_block_id),
                    doh_subdomain: Ok(value.doh_subdomain),
                    ecs_support: Ok(value.ecs_support),
                    endpoints: Ok(value.endpoints),
                    id: Ok(value.id),
                    ip: Ok(value.ip),
                    ipv4_destination: Ok(value.ipv4_destination),
                    ipv4_destination_backup: Ok(value.ipv4_destination_backup),
                    name: Ok(value.name),
                    networks: Ok(value.networks),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayLocationsCreateZeroTrustGatewayLocationBody {
            client_default: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayClientDefault>,
                ::std::string::String,
            >,
            dns_destination_ips_id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpsIdWrite>,
                ::std::string::String,
            >,
            ecs_support: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEcsSupport>,
                ::std::string::String,
            >,
            endpoints: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEndpoints>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::ZeroTrustGatewaySchemasName, ::std::string::String>,
            networks: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIpv4Networks>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayLocationsCreateZeroTrustGatewayLocationBody {
            fn default() -> Self {
                Self {
                    client_default: Ok(Default::default()),
                    dns_destination_ips_id: Ok(Default::default()),
                    ecs_support: Ok(Default::default()),
                    endpoints: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    networks: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayLocationsCreateZeroTrustGatewayLocationBody {
            pub fn client_default<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayClientDefault>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.client_default = value.try_into().map_err(|e| {
                    format!("error converting supplied value for client_default: {e}")
                });
                self
            }
            pub fn dns_destination_ips_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpsIdWrite>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dns_destination_ips_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for dns_destination_ips_id: {e}")
                });
                self
            }
            pub fn ecs_support<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayEcsSupport>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ecs_support = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ecs_support: {e}"));
                self
            }
            pub fn endpoints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayEndpoints>>,
                T::Error: ::std::fmt::Display,
            {
                self.endpoints = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for endpoints: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewaySchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn networks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayIpv4Networks>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.networks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for networks: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayLocationsCreateZeroTrustGatewayLocationBody>
            for super::ZeroTrustGatewayLocationsCreateZeroTrustGatewayLocationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayLocationsCreateZeroTrustGatewayLocationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    client_default: value.client_default?,
                    dns_destination_ips_id: value.dns_destination_ips_id?,
                    ecs_support: value.ecs_support?,
                    endpoints: value.endpoints?,
                    name: value.name?,
                    networks: value.networks?,
                })
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayLocationsUpdateZeroTrustGatewayLocationBody {
            client_default: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayClientDefault>,
                ::std::string::String,
            >,
            dns_destination_ips_id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpsIdWrite>,
                ::std::string::String,
            >,
            ecs_support: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEcsSupport>,
                ::std::string::String,
            >,
            endpoints: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEndpoints>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::ZeroTrustGatewaySchemasName, ::std::string::String>,
            networks: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIpv4Networks>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayLocationsUpdateZeroTrustGatewayLocationBody {
            fn default() -> Self {
                Self {
                    client_default: Ok(Default::default()),
                    dns_destination_ips_id: Ok(Default::default()),
                    ecs_support: Ok(Default::default()),
                    endpoints: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    networks: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayLocationsUpdateZeroTrustGatewayLocationBody {
            pub fn client_default<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayClientDefault>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.client_default = value.try_into().map_err(|e| {
                    format!("error converting supplied value for client_default: {e}")
                });
                self
            }
            pub fn dns_destination_ips_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDnsDestinationIpsIdWrite>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dns_destination_ips_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for dns_destination_ips_id: {e}")
                });
                self
            }
            pub fn ecs_support<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayEcsSupport>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ecs_support = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ecs_support: {e}"));
                self
            }
            pub fn endpoints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayEndpoints>>,
                T::Error: ::std::fmt::Display,
            {
                self.endpoints = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for endpoints: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewaySchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn networks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayIpv4Networks>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.networks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for networks: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayLocationsUpdateZeroTrustGatewayLocationBody>
            for super::ZeroTrustGatewayLocationsUpdateZeroTrustGatewayLocationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayLocationsUpdateZeroTrustGatewayLocationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    client_default: value.client_default?,
                    dns_destination_ips_id: value.dns_destination_ips_id?,
                    ecs_support: value.ecs_support?,
                    endpoints: value.endpoints?,
                    name: value.name?,
                    networks: value.networks?,
                })
            }
        }

    ///`ZeroTrustGatewayMessages`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    []
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "uniqueItems": true,
    ///    "required": [
    ///      "code",
    ///      "message"
    ///    ],
    ///    "properties": {
    ///      "code": {
    ///        "type": "integer",
    ///        "minimum": 1000.0
    ///      },
    ///      "message": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayMessages(pub ::std::vec::Vec<ZeroTrustGatewayMessagesItem>);

    impl ::std::ops::Deref for ZeroTrustGatewayMessages {
        type Target = ::std::vec::Vec<ZeroTrustGatewayMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<ZeroTrustGatewayMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayMessages>
        for ::std::vec::Vec<ZeroTrustGatewayMessagesItem>
    {
        fn from(value: ZeroTrustGatewayMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZeroTrustGatewayMessagesItem>>
        for ZeroTrustGatewayMessages
    {
        fn from(value: ::std::vec::Vec<ZeroTrustGatewayMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayMessagesItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayMessagesItem> for super::ZeroTrustGatewayMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayMessagesItem> for ZeroTrustGatewayMessagesItem {
            fn from(value: super::ZeroTrustGatewayMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayName(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayName> for ::std::string::String {
        fn from(value: ZeroTrustGatewayName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewayName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Configure the message the user's device shows during an antivirus scan.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configure the message the user's device shows during an
    /// antivirus scan.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Specify whether to enable notifications.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "include_context": {
    ///      "description": "Specify whether to include context information as
    /// query parameters.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "msg": {
    ///      "description": "Specify the message to show in the notification.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "support_url": {
    ///      "description": "Specify a URL that directs users to more
    /// information. If unset, the notification opens a block page.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayNotificationSettings(
        pub ::std::option::Option<ZeroTrustGatewayNotificationSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayNotificationSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayNotificationSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayNotificationSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayNotificationSettings>
        for ::std::option::Option<ZeroTrustGatewayNotificationSettingsInner>
    {
        fn from(value: ZeroTrustGatewayNotificationSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayNotificationSettingsInner>>
        for ZeroTrustGatewayNotificationSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayNotificationSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayNotificationSettingsInner {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            include_context:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            msg: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            support_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayNotificationSettingsInner {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    include_context: Ok(Default::default()),
                    msg: Ok(Default::default()),
                    support_url: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayNotificationSettingsInner {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn include_context<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.include_context = value.try_into().map_err(|e| {
                    format!("error converting supplied value for include_context: {e}")
                });
                self
            }
            pub fn msg<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.msg = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for msg: {e}"));
                self
            }
            pub fn support_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.support_url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for support_url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayNotificationSettingsInner>
            for super::ZeroTrustGatewayNotificationSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayNotificationSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    include_context: value.include_context?,
                    msg: value.msg?,
                    support_url: value.support_url?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayNotificationSettingsInner>
            for ZeroTrustGatewayNotificationSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayNotificationSettingsInner) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    include_context: Ok(value.include_context),
                    msg: Ok(value.msg),
                    support_url: Ok(value.support_url),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayPacfile {
            contents: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayContents>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPacfilesComponentsSchemasDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPacfilesComponentsSchemasName>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySlug>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayUrl>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayPacfile {
            fn default() -> Self {
                Self {
                    contents: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                    url: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayPacfile {
            pub fn contents<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayContents>>,
                T::Error: ::std::fmt::Display,
            {
                self.contents = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for contents: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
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
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayPacfilesComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySlug>>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for slug: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayPacfile> for super::ZeroTrustGatewayPacfile {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayPacfile,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    contents: value.contents?,
                    created_at: value.created_at?,
                    description: value.description?,
                    id: value.id?,
                    name: value.name?,
                    slug: value.slug?,
                    updated_at: value.updated_at?,
                    url: value.url?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayPacfile> for ZeroTrustGatewayPacfile {
            fn from(value: super::ZeroTrustGatewayPacfile) -> Self {
                Self {
                    contents: Ok(value.contents),
                    created_at: Ok(value.created_at),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    slug: Ok(value.slug),
                    updated_at: Ok(value.updated_at),
                    url: Ok(value.url),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayPacfilesComponentsSchemasDescription(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayPacfilesComponentsSchemasDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayPacfilesComponentsSchemasDescription>
        for ::std::string::String
    {
        fn from(value: ZeroTrustGatewayPacfilesComponentsSchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayPacfilesComponentsSchemasDescription {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayPacfilesComponentsSchemasDescription {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayPacfilesComponentsSchemasResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<
                    super::ZeroTrustGatewayPacfilesComponentsSchemasResponseCollectionResultItem,
                >,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayPacfilesComponentsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayPacfilesComponentsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }            pub fn result < T > (mut self , value : T) -> Self where T : :: std :: convert :: TryInto < :: std :: vec :: Vec < super :: ZeroTrustGatewayPacfilesComponentsSchemasResponseCollectionResultItem > > , T :: Error : :: std :: fmt :: Display ,{
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayPacfilesComponentsSchemasResponseCollection>
            for super::ZeroTrustGatewayPacfilesComponentsSchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayPacfilesComponentsSchemasResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayPacfilesComponentsSchemasResponseCollectionResultItem {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPacfilesComponentsSchemasDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPacfilesComponentsSchemasName>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySlug>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayUrl>,
                ::std::string::String,
            >,
        }

        impl ZeroTrustGatewayPacfilesComponentsSchemasResponseCollectionResultItem {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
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
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayPacfilesComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySlug>>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for slug: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPacfile>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayPacfile>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse>
            for super::ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse>
            for ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse
        {
            fn from(value: super::ZeroTrustGatewayPacfilesComponentsSchemasSingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayPacfilesUpdateBody {
            contents: ::std::result::Result<super::ZeroTrustGatewayContents, ::std::string::String>,
            description: ::std::result::Result<
                super::ZeroTrustGatewayPacfilesComponentsSchemasDescription,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayPacfilesComponentsSchemasName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayPacfilesUpdateBody {
            fn default() -> Self {
                Self {
                    contents: Err("no value supplied for contents".to_string()),
                    description: Err("no value supplied for description".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayPacfilesUpdateBody {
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
                    super::ZeroTrustGatewayPacfilesComponentsSchemasDescription,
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
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayPacfilesUpdateBody>
            for super::ZeroTrustGatewayPacfilesUpdateBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayPacfilesUpdateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    contents: value.contents?,
                    description: value.description?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayPacfilesUpdateBody>
            for ZeroTrustGatewayPacfilesUpdateBody
        {
            fn from(value: super::ZeroTrustGatewayPacfilesUpdateBody) -> Self {
                Self {
                    contents: Ok(value.contents),
                    description: Ok(value.description),
                    name: Ok(value.name),
                }
            }
        }

    ///Set the order of your rules. Lower values indicate higher precedence. At each processing phase, evaluate applicable rules in ascending order of this value. Refer to [Order of enforcement](http://developers.cloudflare.com/learning-paths/secure-internet-traffic/understand-policies/order-of-enforcement/#manage-precedence-with-terraform) to manage precedence via Terraform.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Set the order of your rules. Lower values indicate higher precedence. At each processing phase, evaluate applicable rules in ascending order of this value. Refer to [Order of enforcement](http://developers.cloudflare.com/learning-paths/secure-internet-traffic/understand-policies/order-of-enforcement/#manage-precedence-with-terraform) to manage precedence via Terraform.",
    ///  "type": "integer",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayPrecedence(pub i64);

    impl ::std::ops::Deref for ZeroTrustGatewayPrecedence {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayPrecedence> for i64 {
        fn from(value: ZeroTrustGatewayPrecedence) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ZeroTrustGatewayPrecedence {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayPrecedence {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayPrecedence {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayPrecedence {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayPrecedence {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Specify whether to detect protocols from the initial bytes of client
    /// traffic.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify whether to detect protocols from the initial
    /// bytes of client traffic.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Specify whether to detect protocols from the
    /// initial bytes of client traffic.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayProtocolDetection(
        pub ::std::option::Option<ZeroTrustGatewayProtocolDetectionInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayProtocolDetection {
        type Target = ::std::option::Option<ZeroTrustGatewayProtocolDetectionInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayProtocolDetectionInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayProtocolDetection>
        for ::std::option::Option<ZeroTrustGatewayProtocolDetectionInner>
    {
        fn from(value: ZeroTrustGatewayProtocolDetection) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayProtocolDetectionInner>>
        for ZeroTrustGatewayProtocolDetection
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayProtocolDetectionInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProtocolDetectionInner {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayProtocolDetectionInner {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayProtocolDetectionInner {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayProtocolDetectionInner>
            for super::ZeroTrustGatewayProtocolDetectionInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayProtocolDetectionInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayProtocolDetectionInner>
            for ZeroTrustGatewayProtocolDetectionInner
        {
            fn from(value: super::ZeroTrustGatewayProtocolDetectionInner) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayProviderName(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayProviderName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayProviderName> for ::std::string::String {
        fn from(value: ZeroTrustGatewayProviderName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewayProviderName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayProviderName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayProviderName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProxyEndpointIdentity {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                ::std::string::String,
            >,
            kind: ::std::result::Result<
                super::ZeroTrustGatewayProxyEndpointIdentityKind,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                ::std::string::String,
            >,
            subdomain: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasSubdomain>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayProxyEndpointIdentity {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    kind: Err("no value supplied for kind".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    subdomain: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayProxyEndpointIdentity {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn kind<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayProxyEndpointIdentityKind>,
                T::Error: ::std::fmt::Display,
            {
                self.kind = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kind: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn subdomain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasSubdomain>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subdomain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subdomain: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayProxyEndpointIdentity>
            for super::ZeroTrustGatewayProxyEndpointIdentity
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayProxyEndpointIdentity,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    id: value.id?,
                    kind: value.kind?,
                    name: value.name?,
                    subdomain: value.subdomain?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayProxyEndpointIdentity>
            for ZeroTrustGatewayProxyEndpointIdentity
        {
            fn from(value: super::ZeroTrustGatewayProxyEndpointIdentity) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    id: Ok(value.id),
                    kind: Ok(value.kind),
                    name: Ok(value.name),
                    subdomain: Ok(value.subdomain),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProxyEndpointIdentityCreate {
            kind: ::std::result::Result<
                super::ZeroTrustGatewayProxyEndpointIdentityCreateKind,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayProxyEndpointIdentityCreate {
            fn default() -> Self {
                Self {
                    kind: Err("no value supplied for kind".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayProxyEndpointIdentityCreate {
            pub fn kind<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayProxyEndpointIdentityCreateKind>,
                T::Error: ::std::fmt::Display,
            {
                self.kind = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kind: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayProxyEndpointIdentityCreate>
            for super::ZeroTrustGatewayProxyEndpointIdentityCreate
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayProxyEndpointIdentityCreate,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    kind: value.kind?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayProxyEndpointIdentityCreate>
            for ZeroTrustGatewayProxyEndpointIdentityCreate
        {
            fn from(value: super::ZeroTrustGatewayProxyEndpointIdentityCreate) -> Self {
                Self {
                    kind: Ok(value.kind),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayProxyEndpointIdentityCreateKind {
        #[serde(rename = "identity")]
        Identity,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayProxyEndpointIdentityCreateKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Identity => f.write_str("identity"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayProxyEndpointIdentityCreateKind {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "identity" => Ok(Self::Identity),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayProxyEndpointIdentityCreateKind {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProxyEndpointIp {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                ::std::string::String,
            >,
            ips: ::std::result::Result<super::ZeroTrustGatewayIps, ::std::string::String>,
            kind: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayProxyEndpointIpKind>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                ::std::string::String,
            >,
            subdomain: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasSubdomain>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayProxyEndpointIp {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    ips: Err("no value supplied for ips".to_string()),
                    kind: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    subdomain: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayProxyEndpointIp {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn ips<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayIps>,
                T::Error: ::std::fmt::Display,
            {
                self.ips = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ips: {e}"));
                self
            }
            pub fn kind<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayProxyEndpointIpKind>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.kind = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kind: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn subdomain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasSubdomain>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subdomain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subdomain: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayProxyEndpointIp>
            for super::ZeroTrustGatewayProxyEndpointIp
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayProxyEndpointIp,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    id: value.id?,
                    ips: value.ips?,
                    kind: value.kind?,
                    name: value.name?,
                    subdomain: value.subdomain?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayProxyEndpointIp>
            for ZeroTrustGatewayProxyEndpointIp
        {
            fn from(value: super::ZeroTrustGatewayProxyEndpointIp) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    id: Ok(value.id),
                    ips: Ok(value.ips),
                    kind: Ok(value.kind),
                    name: Ok(value.name),
                    subdomain: Ok(value.subdomain),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProxyEndpointIpCreate {
            ips: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            kind: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayProxyEndpointIpCreateKind>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayProxyEndpointIpCreate {
            fn default() -> Self {
                Self {
                    ips: Err("no value supplied for ips".to_string()),
                    kind: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayProxyEndpointIpCreate {
            pub fn ips<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.ips = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ips: {e}"));
                self
            }
            pub fn kind<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayProxyEndpointIpCreateKind>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.kind = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kind: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayProxyEndpointIpCreate>
            for super::ZeroTrustGatewayProxyEndpointIpCreate
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayProxyEndpointIpCreate,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ips: value.ips?,
                    kind: value.kind?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayProxyEndpointIpCreate>
            for ZeroTrustGatewayProxyEndpointIpCreate
        {
            fn from(value: super::ZeroTrustGatewayProxyEndpointIpCreate) -> Self {
                Self {
                    ips: Ok(value.ips),
                    kind: Ok(value.kind),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayProxyEndpointIpCreateKind {
        #[serde(rename = "ip")]
        Ip,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayProxyEndpointIpCreateKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Ip => f.write_str("ip"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayProxyEndpointIpCreateKind {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "ip" => Ok(Self::Ip),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayProxyEndpointIpCreateKind {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZeroTrustGatewayProxyEndpointIpCreateKind {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewayProxyEndpointIpCreateKind {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZeroTrustGatewayProxyEndpoints`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/zero-trust-gateway_proxy-endpoint-ip"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_proxy-endpoint-identity"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZeroTrustGatewayProxyEndpoints {
        Ip(ZeroTrustGatewayProxyEndpointIp),
        Identity(ZeroTrustGatewayProxyEndpointIdentity),
    }

    impl ::std::convert::From<ZeroTrustGatewayProxyEndpointIp> for ZeroTrustGatewayProxyEndpoints {
        fn from(value: ZeroTrustGatewayProxyEndpointIp) -> Self {
            Self::Ip(value)
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayProxyEndpointIdentity>
        for ZeroTrustGatewayProxyEndpoints
    {
        fn from(value: ZeroTrustGatewayProxyEndpointIdentity) -> Self {
            Self::Identity(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProxyEndpointsComponentsSchemasResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayProxyEndpoints>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayProxyEndpointsComponentsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayProxyEndpointsComponentsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayProxyEndpoints>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProxyEndpointsComponentsSchemasSingleResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayProxyEndpoints>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayProxyEndpointsComponentsSchemasSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayProxyEndpointsComponentsSchemasSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayProxyEndpoints>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayProxyEndpointsComponentsSchemasSingleResponse>
            for super::ZeroTrustGatewayProxyEndpointsComponentsSchemasSingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayProxyEndpointsComponentsSchemasSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

    ///`ZeroTrustGatewayProxyEndpointsCreateProxyEndpointBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_proxy-endpoint-ip-create"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zero-trust-gateway_proxy-endpoint-identity-create"
    ///    }
    ///  ],
    ///  "properties": {
    ///    "kind": {
    ///      "description": "The proxy endpoint kind.",
    ///      "type": "string",
    ///      "enum": [
    ///        "ip",
    ///        "identity"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZeroTrustGatewayProxyEndpointsCreateProxyEndpointBody {
        IpCreate(ZeroTrustGatewayProxyEndpointIpCreate),
        IdentityCreate(ZeroTrustGatewayProxyEndpointIdentityCreate),
    }

    impl ::std::convert::From<ZeroTrustGatewayProxyEndpointIpCreate>
        for ZeroTrustGatewayProxyEndpointsCreateProxyEndpointBody
    {
        fn from(value: ZeroTrustGatewayProxyEndpointIpCreate) -> Self {
            Self::IpCreate(value)
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayProxyEndpointIdentityCreate>
        for ZeroTrustGatewayProxyEndpointsCreateProxyEndpointBody
    {
        fn from(value: ZeroTrustGatewayProxyEndpointIdentityCreate) -> Self {
            Self::IdentityCreate(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody {
            ips: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIps>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody {
            fn default() -> Self {
                Self {
                    ips: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody {
            pub fn ips<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayIps>>,
                T::Error: ::std::fmt::Display,
            {
                self.ips = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ips: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayProxyEndpointsComponentsSchemasName,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody>
            for super::ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ips: value.ips?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody>
            for ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody
        {
            fn from(value: super::ZeroTrustGatewayProxyEndpointsUpdateProxyEndpointBody) -> Self {
                Self {
                    ips: Ok(value.ips),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayPublicKey(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayPublicKey {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayPublicKey> for ::std::string::String {
        fn from(value: ZeroTrustGatewayPublicKey) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewayPublicKey {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayPublicKey {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayPublicKey {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Indicate that this rule is shared via the Orgs API and read only.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate that this rule is shared via the Orgs API and
    /// read only.",
    ///  "readOnly": true,
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayReadOnly(pub bool);

    impl ::std::ops::Deref for ZeroTrustGatewayReadOnly {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayReadOnly> for bool {
        fn from(value: ZeroTrustGatewayReadOnly) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZeroTrustGatewayReadOnly {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayReadOnly {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayReadOnly {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayReadOnly {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayReadOnly {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ZeroTrustGatewayReadOnlyTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayReadOnlyTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for ZeroTrustGatewayReadOnlyTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayReadOnlyTimestamp>
        for ::chrono::DateTime<::chrono::offset::Utc>
    {
        fn from(value: ZeroTrustGatewayReadOnlyTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayReadOnlyTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayReadOnlyTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayReadOnlyTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayReadOnlyTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayCertificates>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayCertificates>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayResponseCollection>
            for super::ZeroTrustGatewayResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayResponseCollection>
            for ZeroTrustGatewayResponseCollection
        {
            fn from(value: super::ZeroTrustGatewayResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayResultInfo {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for page: {e}"));
                self
            }
            pub fn per_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.per_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for per_page: {e}"));
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayResultInfo> for super::ZeroTrustGatewayResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayResultInfo> for ZeroTrustGatewayResultInfo {
            fn from(value: super::ZeroTrustGatewayResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettings {
            add_headers: ::std::result::Result<
                ::std::option::Option<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::vec::Vec<::std::string::String>,
                    >,
                >,
                ::std::string::String,
            >,
            allow_child_bypass:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            audit_ssh: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsAuditSsh>,
                ::std::string::String,
            >,
            biso_admin_controls: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControls>,
                ::std::string::String,
            >,
            block_page: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBlockPage>,
                ::std::string::String,
            >,
            block_page_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            block_reason: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            bypass_parent_rule:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            check_session: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsCheckSession>,
                ::std::string::String,
            >,
            dns_resolvers: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsDnsResolvers>,
                ::std::string::String,
            >,
            egress: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsEgress>,
                ::std::string::String,
            >,
            forensic_copy: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsForensicCopy>,
                ::std::string::String,
            >,
            ignore_cname_category_matches:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            insecure_disable_dnssec_validation:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            ip_categories:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            ip_indicator_feeds:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            l4override: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsL4override>,
                ::std::string::String,
            >,
            notification_settings: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsNotificationSettings>,
                ::std::string::String,
            >,
            override_host: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            override_ips: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            payload_log: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsPayloadLog>,
                ::std::string::String,
            >,
            quarantine: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsQuarantine>,
                ::std::string::String,
            >,
            redirect: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsRedirect>,
                ::std::string::String,
            >,
            resolve_dns_internally: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsResolveDnsInternally>,
                ::std::string::String,
            >,
            resolve_dns_through_cloudflare:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            untrusted_cert: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsUntrustedCert>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettings {
            fn default() -> Self {
                Self {
                    add_headers: Ok(Default::default()),
                    allow_child_bypass: Ok(Default::default()),
                    audit_ssh: Ok(Default::default()),
                    biso_admin_controls: Ok(Default::default()),
                    block_page: Ok(Default::default()),
                    block_page_enabled: Ok(Default::default()),
                    block_reason: Ok(Default::default()),
                    bypass_parent_rule: Ok(Default::default()),
                    check_session: Ok(Default::default()),
                    dns_resolvers: Ok(Default::default()),
                    egress: Ok(Default::default()),
                    forensic_copy: Ok(Default::default()),
                    ignore_cname_category_matches: Ok(Default::default()),
                    insecure_disable_dnssec_validation: Ok(Default::default()),
                    ip_categories: Ok(Default::default()),
                    ip_indicator_feeds: Ok(Default::default()),
                    l4override: Ok(Default::default()),
                    notification_settings: Ok(Default::default()),
                    override_host: Ok(Default::default()),
                    override_ips: Ok(Default::default()),
                    payload_log: Ok(Default::default()),
                    quarantine: Ok(Default::default()),
                    redirect: Ok(Default::default()),
                    resolve_dns_internally: Ok(Default::default()),
                    resolve_dns_through_cloudflare: Ok(Default::default()),
                    untrusted_cert: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettings {
            pub fn add_headers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            ::std::vec::Vec<::std::string::String>,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.add_headers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for add_headers: {e}"));
                self
            }
            pub fn allow_child_bypass<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.allow_child_bypass = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_child_bypass: {e}")
                });
                self
            }
            pub fn audit_ssh<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsAuditSsh>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.audit_ssh = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for audit_ssh: {e}"));
                self
            }
            pub fn biso_admin_controls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControls>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.biso_admin_controls = value.try_into().map_err(|e| {
                    format!("error converting supplied value for biso_admin_controls: {e}")
                });
                self
            }
            pub fn block_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBlockPage>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.block_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for block_page: {e}"));
                self
            }
            pub fn block_page_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.block_page_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for block_page_enabled: {e}")
                });
                self
            }
            pub fn block_reason<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.block_reason = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for block_reason: {e}"));
                self
            }
            pub fn bypass_parent_rule<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.bypass_parent_rule = value.try_into().map_err(|e| {
                    format!("error converting supplied value for bypass_parent_rule: {e}")
                });
                self
            }
            pub fn check_session<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsCheckSession>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.check_session = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for check_session: {e}"));
                self
            }
            pub fn dns_resolvers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsDnsResolvers>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dns_resolvers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dns_resolvers: {e}"));
                self
            }
            pub fn egress<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsEgress>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.egress = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for egress: {e}"));
                self
            }
            pub fn forensic_copy<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsForensicCopy>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.forensic_copy = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for forensic_copy: {e}"));
                self
            }
            pub fn ignore_cname_category_matches<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.ignore_cname_category_matches = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for ignore_cname_category_matches: {e}"
                    )
                });
                self
            }
            pub fn insecure_disable_dnssec_validation<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self . insecure_disable_dnssec_validation = value . try_into () . map_err (| e | format ! ("error converting supplied value for insecure_disable_dnssec_validation: {e}")) ;
                self
            }
            pub fn ip_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_categories = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip_categories: {e}"));
                self
            }
            pub fn ip_indicator_feeds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_indicator_feeds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for ip_indicator_feeds: {e}")
                });
                self
            }
            pub fn l4override<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsL4override>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.l4override = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for l4override: {e}"));
                self
            }
            pub fn notification_settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsNotificationSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.notification_settings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for notification_settings: {e}")
                });
                self
            }
            pub fn override_host<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.override_host = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for override_host: {e}"));
                self
            }
            pub fn override_ips<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.override_ips = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for override_ips: {e}"));
                self
            }
            pub fn payload_log<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsPayloadLog>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.payload_log = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for payload_log: {e}"));
                self
            }
            pub fn quarantine<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsQuarantine>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.quarantine = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for quarantine: {e}"));
                self
            }
            pub fn redirect<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsRedirect>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.redirect = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for redirect: {e}"));
                self
            }
            pub fn resolve_dns_internally<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsResolveDnsInternally>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.resolve_dns_internally = value.try_into().map_err(|e| {
                    format!("error converting supplied value for resolve_dns_internally: {e}")
                });
                self
            }
            pub fn resolve_dns_through_cloudflare<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.resolve_dns_through_cloudflare = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for resolve_dns_through_cloudflare: {e}"
                    )
                });
                self
            }
            pub fn untrusted_cert<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsUntrustedCert>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.untrusted_cert = value.try_into().map_err(|e| {
                    format!("error converting supplied value for untrusted_cert: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettings> for super::ZeroTrustGatewayRuleSettings {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    add_headers: value.add_headers?,
                    allow_child_bypass: value.allow_child_bypass?,
                    audit_ssh: value.audit_ssh?,
                    biso_admin_controls: value.biso_admin_controls?,
                    block_page: value.block_page?,
                    block_page_enabled: value.block_page_enabled?,
                    block_reason: value.block_reason?,
                    bypass_parent_rule: value.bypass_parent_rule?,
                    check_session: value.check_session?,
                    dns_resolvers: value.dns_resolvers?,
                    egress: value.egress?,
                    forensic_copy: value.forensic_copy?,
                    ignore_cname_category_matches: value.ignore_cname_category_matches?,
                    insecure_disable_dnssec_validation: value.insecure_disable_dnssec_validation?,
                    ip_categories: value.ip_categories?,
                    ip_indicator_feeds: value.ip_indicator_feeds?,
                    l4override: value.l4override?,
                    notification_settings: value.notification_settings?,
                    override_host: value.override_host?,
                    override_ips: value.override_ips?,
                    payload_log: value.payload_log?,
                    quarantine: value.quarantine?,
                    redirect: value.redirect?,
                    resolve_dns_internally: value.resolve_dns_internally?,
                    resolve_dns_through_cloudflare: value.resolve_dns_through_cloudflare?,
                    untrusted_cert: value.untrusted_cert?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettings> for ZeroTrustGatewayRuleSettings {
            fn from(value: super::ZeroTrustGatewayRuleSettings) -> Self {
                Self {
                    add_headers: Ok(value.add_headers),
                    allow_child_bypass: Ok(value.allow_child_bypass),
                    audit_ssh: Ok(value.audit_ssh),
                    biso_admin_controls: Ok(value.biso_admin_controls),
                    block_page: Ok(value.block_page),
                    block_page_enabled: Ok(value.block_page_enabled),
                    block_reason: Ok(value.block_reason),
                    bypass_parent_rule: Ok(value.bypass_parent_rule),
                    check_session: Ok(value.check_session),
                    dns_resolvers: Ok(value.dns_resolvers),
                    egress: Ok(value.egress),
                    forensic_copy: Ok(value.forensic_copy),
                    ignore_cname_category_matches: Ok(value.ignore_cname_category_matches),
                    insecure_disable_dnssec_validation: Ok(value.insecure_disable_dnssec_validation),
                    ip_categories: Ok(value.ip_categories),
                    ip_indicator_feeds: Ok(value.ip_indicator_feeds),
                    l4override: Ok(value.l4override),
                    notification_settings: Ok(value.notification_settings),
                    override_host: Ok(value.override_host),
                    override_ips: Ok(value.override_ips),
                    payload_log: Ok(value.payload_log),
                    quarantine: Ok(value.quarantine),
                    redirect: Ok(value.redirect),
                    resolve_dns_internally: Ok(value.resolve_dns_internally),
                    resolve_dns_through_cloudflare: Ok(value.resolve_dns_through_cloudflare),
                    untrusted_cert: Ok(value.untrusted_cert),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsAuditSsh {
            command_logging:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsAuditSsh {
            fn default() -> Self {
                Self {
                    command_logging: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsAuditSsh {
            pub fn command_logging<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.command_logging = value.try_into().map_err(|e| {
                    format!("error converting supplied value for command_logging: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsAuditSsh>
            for super::ZeroTrustGatewayRuleSettingsAuditSsh
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsAuditSsh,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    command_logging: value.command_logging?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsAuditSsh>
            for ZeroTrustGatewayRuleSettingsAuditSsh
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsAuditSsh) -> Self {
                Self {
                    command_logging: Ok(value.command_logging),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsBisoAdminControls {
            copy: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsCopy>,
                ::std::string::String,
            >,
            dcp: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            dd: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            dk: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            download: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsDownload>,
                ::std::string::String,
            >,
            dp: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            du: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            keyboard: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsKeyboard>,
                ::std::string::String,
            >,
            paste: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsPaste>,
                ::std::string::String,
            >,
            printing: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsPrinting>,
                ::std::string::String,
            >,
            upload: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsUpload>,
                ::std::string::String,
            >,
            version: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsVersion>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsBisoAdminControls {
            fn default() -> Self {
                Self {
                    copy: Ok(Default::default()),
                    dcp: Ok(Default::default()),
                    dd: Ok(Default::default()),
                    dk: Ok(Default::default()),
                    download: Ok(Default::default()),
                    dp: Ok(Default::default()),
                    du: Ok(Default::default()),
                    keyboard: Ok(Default::default()),
                    paste: Ok(Default::default()),
                    printing: Ok(Default::default()),
                    upload: Ok(Default::default()),
                    version: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsBisoAdminControls {
            pub fn copy<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsBisoAdminControlsCopy>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.copy = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for copy: {e}"));
                self
            }
            pub fn dcp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.dcp = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dcp: {e}"));
                self
            }
            pub fn dd<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.dd = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dd: {e}"));
                self
            }
            pub fn dk<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.dk = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dk: {e}"));
                self
            }
            pub fn download<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayRuleSettingsBisoAdminControlsDownload,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.download = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for download: {e}"));
                self
            }
            pub fn dp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.dp = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dp: {e}"));
                self
            }
            pub fn du<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.du = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for du: {e}"));
                self
            }
            pub fn keyboard<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayRuleSettingsBisoAdminControlsKeyboard,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.keyboard = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for keyboard: {e}"));
                self
            }
            pub fn paste<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayRuleSettingsBisoAdminControlsPaste,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.paste = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for paste: {e}"));
                self
            }
            pub fn printing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayRuleSettingsBisoAdminControlsPrinting,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.printing = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for printing: {e}"));
                self
            }
            pub fn upload<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayRuleSettingsBisoAdminControlsUpload,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.upload = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for upload: {e}"));
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayRuleSettingsBisoAdminControlsVersion,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for version: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsBisoAdminControls>
            for super::ZeroTrustGatewayRuleSettingsBisoAdminControls
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsBisoAdminControls,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    copy: value.copy?,
                    dcp: value.dcp?,
                    dd: value.dd?,
                    dk: value.dk?,
                    download: value.download?,
                    dp: value.dp?,
                    du: value.du?,
                    keyboard: value.keyboard?,
                    paste: value.paste?,
                    printing: value.printing?,
                    upload: value.upload?,
                    version: value.version?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsBisoAdminControls>
            for ZeroTrustGatewayRuleSettingsBisoAdminControls
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsBisoAdminControls) -> Self {
                Self {
                    copy: Ok(value.copy),
                    dcp: Ok(value.dcp),
                    dd: Ok(value.dd),
                    dk: Ok(value.dk),
                    download: Ok(value.download),
                    dp: Ok(value.dp),
                    du: Ok(value.du),
                    keyboard: Ok(value.keyboard),
                    paste: Ok(value.paste),
                    printing: Ok(value.printing),
                    upload: Ok(value.upload),
                    version: Ok(value.version),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayRuleSettingsBisoAdminControlsCopy {
        #[serde(rename = "enabled")]
        Enabled,
        #[serde(rename = "disabled")]
        Disabled,
        #[serde(rename = "remote_only")]
        RemoteOnly,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayRuleSettingsBisoAdminControlsCopy {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Enabled => f.write_str("enabled"),
                Self::Disabled => f.write_str("disabled"),
                Self::RemoteOnly => f.write_str("remote_only"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayRuleSettingsBisoAdminControlsCopy {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "enabled" => Ok(Self::Enabled),
                "disabled" => Ok(Self::Disabled),
                "remote_only" => Ok(Self::RemoteOnly),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayRuleSettingsBisoAdminControlsCopy {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsBlockPage {
            include_context:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            target_uri: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsBlockPage {
            fn default() -> Self {
                Self {
                    include_context: Ok(Default::default()),
                    target_uri: Err("no value supplied for target_uri".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsBlockPage {
            pub fn include_context<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.include_context = value.try_into().map_err(|e| {
                    format!("error converting supplied value for include_context: {e}")
                });
                self
            }
            pub fn target_uri<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.target_uri = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target_uri: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsBlockPage>
            for super::ZeroTrustGatewayRuleSettingsBlockPage
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsBlockPage,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    include_context: value.include_context?,
                    target_uri: value.target_uri?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsBlockPage>
            for ZeroTrustGatewayRuleSettingsBlockPage
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsBlockPage) -> Self {
                Self {
                    include_context: Ok(value.include_context),
                    target_uri: Ok(value.target_uri),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsCheckSession {
            duration: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enforce: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsCheckSession {
            fn default() -> Self {
                Self {
                    duration: Ok(Default::default()),
                    enforce: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsCheckSession {
            pub fn duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.duration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for duration: {e}"));
                self
            }
            pub fn enforce<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enforce = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enforce: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsCheckSession>
            for super::ZeroTrustGatewayRuleSettingsCheckSession
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsCheckSession,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    duration: value.duration?,
                    enforce: value.enforce?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsCheckSession>
            for ZeroTrustGatewayRuleSettingsCheckSession
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsCheckSession) -> Self {
                Self {
                    duration: Ok(value.duration),
                    enforce: Ok(value.enforce),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsDnsResolvers {
            ipv4: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayDnsResolverSettingsV4>,
                ::std::string::String,
            >,
            ipv6: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayDnsResolverSettingsV6>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsDnsResolvers {
            fn default() -> Self {
                Self {
                    ipv4: Ok(Default::default()),
                    ipv6: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsDnsResolvers {
            pub fn ipv4<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZeroTrustGatewayDnsResolverSettingsV4>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ipv4 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ipv4: {e}"));
                self
            }
            pub fn ipv6<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZeroTrustGatewayDnsResolverSettingsV6>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ipv6 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ipv6: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsDnsResolvers>
            for super::ZeroTrustGatewayRuleSettingsDnsResolvers
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsDnsResolvers,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ipv4: value.ipv4?,
                    ipv6: value.ipv6?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsDnsResolvers>
            for ZeroTrustGatewayRuleSettingsDnsResolvers
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsDnsResolvers) -> Self {
                Self {
                    ipv4: Ok(value.ipv4),
                    ipv6: Ok(value.ipv6),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsEgress {
            ipv4: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ipv4_fallback: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ipv6: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsEgress {
            fn default() -> Self {
                Self {
                    ipv4: Ok(Default::default()),
                    ipv4_fallback: Ok(Default::default()),
                    ipv6: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsEgress {
            pub fn ipv4<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ipv4 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ipv4: {e}"));
                self
            }
            pub fn ipv4_fallback<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ipv4_fallback = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ipv4_fallback: {e}"));
                self
            }
            pub fn ipv6<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ipv6 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ipv6: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsEgress>
            for super::ZeroTrustGatewayRuleSettingsEgress
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsEgress,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ipv4: value.ipv4?,
                    ipv4_fallback: value.ipv4_fallback?,
                    ipv6: value.ipv6?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsEgress>
            for ZeroTrustGatewayRuleSettingsEgress
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsEgress) -> Self {
                Self {
                    ipv4: Ok(value.ipv4),
                    ipv4_fallback: Ok(value.ipv4_fallback),
                    ipv6: Ok(value.ipv6),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsForensicCopy {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsForensicCopy {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsForensicCopy {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsForensicCopy>
            for super::ZeroTrustGatewayRuleSettingsForensicCopy
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsForensicCopy,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsForensicCopy>
            for ZeroTrustGatewayRuleSettingsForensicCopy
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsForensicCopy) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsL4override {
            ip: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            port: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsL4override {
            fn default() -> Self {
                Self {
                    ip: Ok(Default::default()),
                    port: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsL4override {
            pub fn ip<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ip = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip: {e}"));
                self
            }
            pub fn port<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.port = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for port: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsL4override>
            for super::ZeroTrustGatewayRuleSettingsL4override
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsL4override,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ip: value.ip?,
                    port: value.port?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsL4override>
            for ZeroTrustGatewayRuleSettingsL4override
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsL4override) -> Self {
                Self {
                    ip: Ok(value.ip),
                    port: Ok(value.port),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsNotificationSettings {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            include_context:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            msg: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            support_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsNotificationSettings {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    include_context: Ok(Default::default()),
                    msg: Ok(Default::default()),
                    support_url: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsNotificationSettings {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn include_context<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.include_context = value.try_into().map_err(|e| {
                    format!("error converting supplied value for include_context: {e}")
                });
                self
            }
            pub fn msg<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.msg = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for msg: {e}"));
                self
            }
            pub fn support_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.support_url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for support_url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsNotificationSettings>
            for super::ZeroTrustGatewayRuleSettingsNotificationSettings
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsNotificationSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    include_context: value.include_context?,
                    msg: value.msg?,
                    support_url: value.support_url?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsNotificationSettings>
            for ZeroTrustGatewayRuleSettingsNotificationSettings
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsNotificationSettings) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    include_context: Ok(value.include_context),
                    msg: Ok(value.msg),
                    support_url: Ok(value.support_url),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsPayloadLog {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsPayloadLog {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsPayloadLog {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsPayloadLog>
            for super::ZeroTrustGatewayRuleSettingsPayloadLog
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsPayloadLog,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsPayloadLog>
            for ZeroTrustGatewayRuleSettingsPayloadLog
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsPayloadLog) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsQuarantine {
            file_types: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayRuleSettingsQuarantineFileTypesItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsQuarantine {
            fn default() -> Self {
                Self {
                    file_types: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsQuarantine {
            pub fn file_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZeroTrustGatewayRuleSettingsQuarantineFileTypesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.file_types = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for file_types: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsQuarantine>
            for super::ZeroTrustGatewayRuleSettingsQuarantine
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsQuarantine,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    file_types: value.file_types?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsQuarantine>
            for ZeroTrustGatewayRuleSettingsQuarantine
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsQuarantine) -> Self {
                Self {
                    file_types: Ok(value.file_types),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayRuleSettingsQuarantineFileTypesItem {
        #[serde(rename = "exe")]
        Exe,
        #[serde(rename = "pdf")]
        Pdf,
        #[serde(rename = "doc")]
        Doc,
        #[serde(rename = "docm")]
        Docm,
        #[serde(rename = "docx")]
        Docx,
        #[serde(rename = "rtf")]
        Rtf,
        #[serde(rename = "ppt")]
        Ppt,
        #[serde(rename = "pptx")]
        Pptx,
        #[serde(rename = "xls")]
        Xls,
        #[serde(rename = "xlsm")]
        Xlsm,
        #[serde(rename = "xlsx")]
        Xlsx,
        #[serde(rename = "zip")]
        Zip,
        #[serde(rename = "rar")]
        Rar,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayRuleSettingsQuarantineFileTypesItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Exe => f.write_str("exe"),
                Self::Pdf => f.write_str("pdf"),
                Self::Doc => f.write_str("doc"),
                Self::Docm => f.write_str("docm"),
                Self::Docx => f.write_str("docx"),
                Self::Rtf => f.write_str("rtf"),
                Self::Ppt => f.write_str("ppt"),
                Self::Pptx => f.write_str("pptx"),
                Self::Xls => f.write_str("xls"),
                Self::Xlsm => f.write_str("xlsm"),
                Self::Xlsx => f.write_str("xlsx"),
                Self::Zip => f.write_str("zip"),
                Self::Rar => f.write_str("rar"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayRuleSettingsQuarantineFileTypesItem {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "exe" => Ok(Self::Exe),
                "pdf" => Ok(Self::Pdf),
                "doc" => Ok(Self::Doc),
                "docm" => Ok(Self::Docm),
                "docx" => Ok(Self::Docx),
                "rtf" => Ok(Self::Rtf),
                "ppt" => Ok(Self::Ppt),
                "pptx" => Ok(Self::Pptx),
                "xls" => Ok(Self::Xls),
                "xlsm" => Ok(Self::Xlsm),
                "xlsx" => Ok(Self::Xlsx),
                "zip" => Ok(Self::Zip),
                "rar" => Ok(Self::Rar),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayRuleSettingsQuarantineFileTypesItem {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsRedirect {
            include_context:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            preserve_path_and_query:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            target_uri: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsRedirect {
            fn default() -> Self {
                Self {
                    include_context: Ok(Default::default()),
                    preserve_path_and_query: Ok(Default::default()),
                    target_uri: Err("no value supplied for target_uri".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsRedirect {
            pub fn include_context<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.include_context = value.try_into().map_err(|e| {
                    format!("error converting supplied value for include_context: {e}")
                });
                self
            }
            pub fn preserve_path_and_query<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.preserve_path_and_query = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preserve_path_and_query: {e}")
                });
                self
            }
            pub fn target_uri<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.target_uri = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target_uri: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsRedirect>
            for super::ZeroTrustGatewayRuleSettingsRedirect
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsRedirect,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    include_context: value.include_context?,
                    preserve_path_and_query: value.preserve_path_and_query?,
                    target_uri: value.target_uri?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsRedirect>
            for ZeroTrustGatewayRuleSettingsRedirect
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsRedirect) -> Self {
                Self {
                    include_context: Ok(value.include_context),
                    preserve_path_and_query: Ok(value.preserve_path_and_query),
                    target_uri: Ok(value.target_uri),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsResolveDnsInternally {
            fallback: ::std::result::Result<
                ::std::option::Option<
                    super::ZeroTrustGatewayRuleSettingsResolveDnsInternallyFallback,
                >,
                ::std::string::String,
            >,
            view_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsResolveDnsInternally {
            fn default() -> Self {
                Self {
                    fallback: Ok(Default::default()),
                    view_id: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsResolveDnsInternally {
            pub fn fallback<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayRuleSettingsResolveDnsInternallyFallback,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.fallback = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fallback: {e}"));
                self
            }
            pub fn view_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.view_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for view_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsResolveDnsInternally>
            for super::ZeroTrustGatewayRuleSettingsResolveDnsInternally
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsResolveDnsInternally,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    fallback: value.fallback?,
                    view_id: value.view_id?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsResolveDnsInternally>
            for ZeroTrustGatewayRuleSettingsResolveDnsInternally
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsResolveDnsInternally) -> Self {
                Self {
                    fallback: Ok(value.fallback),
                    view_id: Ok(value.view_id),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayRuleSettingsResolveDnsInternallyFallback {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "public_dns")]
        PublicDns,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayRuleSettingsResolveDnsInternallyFallback {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::None => f.write_str("none"),
                Self::PublicDns => f.write_str("public_dns"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayRuleSettingsResolveDnsInternallyFallback {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "none" => Ok(Self::None),
                "public_dns" => Ok(Self::PublicDns),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayRuleSettingsResolveDnsInternallyFallback {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRuleSettingsUntrustedCert {
            action: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettingsUntrustedCertAction>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRuleSettingsUntrustedCert {
            fn default() -> Self {
                Self {
                    action: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRuleSettingsUntrustedCert {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettingsUntrustedCertAction>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRuleSettingsUntrustedCert>
            for super::ZeroTrustGatewayRuleSettingsUntrustedCert
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRuleSettingsUntrustedCert,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRuleSettingsUntrustedCert>
            for ZeroTrustGatewayRuleSettingsUntrustedCert
        {
            fn from(value: super::ZeroTrustGatewayRuleSettingsUntrustedCert) -> Self {
                Self {
                    action: Ok(value.action),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewayRuleSettingsUntrustedCertAction {
        #[serde(rename = "pass_through")]
        PassThrough,
        #[serde(rename = "block")]
        Block,
        #[serde(rename = "error")]
        Error,
    }

    impl ::std::fmt::Display for ZeroTrustGatewayRuleSettingsUntrustedCertAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PassThrough => f.write_str("pass_through"),
                Self::Block => f.write_str("block"),
                Self::Error => f.write_str("error"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayRuleSettingsUntrustedCertAction {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "pass_through" => Ok(Self::PassThrough),
                "block" => Ok(Self::Block),
                "error" => Ok(Self::Error),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayRuleSettingsUntrustedCertAction {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRules {
            action: ::std::result::Result<super::ZeroTrustGatewayAction, ::std::string::String>,
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDeletedAt>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasDescription>,
                ::std::string::String,
            >,
            device_posture: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDevicePosture>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<super::ZeroTrustGatewayEnabled, ::std::string::String>,
            expiration: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayExpiration>,
                ::std::string::String,
            >,
            filters: ::std::result::Result<super::ZeroTrustGatewayFilters, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasUuid>,
                ::std::string::String,
            >,
            identity: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIdentity>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayComponentsSchemasName,
                ::std::string::String,
            >,
            precedence:
                ::std::result::Result<super::ZeroTrustGatewayPrecedence, ::std::string::String>,
            read_only: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnly>,
                ::std::string::String,
            >,
            rule_settings: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettings>,
                ::std::string::String,
            >,
            schedule: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchedule>,
                ::std::string::String,
            >,
            sharable: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySharable>,
                ::std::string::String,
            >,
            source_account: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySourceAccount>,
                ::std::string::String,
            >,
            traffic: ::std::result::Result<super::ZeroTrustGatewayTraffic, ::std::string::String>,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            version: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayVersion>,
                ::std::string::String,
            >,
            warning_status: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayWarningStatus>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRules {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    description: Ok(Default::default()),
                    device_posture: Ok(Default::default()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    expiration: Ok(Default::default()),
                    filters: Err("no value supplied for filters".to_string()),
                    id: Ok(Default::default()),
                    identity: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    precedence: Err("no value supplied for precedence".to_string()),
                    read_only: Ok(Default::default()),
                    rule_settings: Ok(Default::default()),
                    schedule: Ok(Default::default()),
                    sharable: Ok(Default::default()),
                    source_account: Ok(Default::default()),
                    traffic: Err("no value supplied for traffic".to_string()),
                    updated_at: Ok(Default::default()),
                    version: Ok(Default::default()),
                    warning_status: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRules {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn device_posture<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDevicePosture>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.device_posture = value.try_into().map_err(|e| {
                    format!("error converting supplied value for device_posture: {e}")
                });
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayEnabled>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn expiration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayExpiration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.expiration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expiration: {e}"));
                self
            }
            pub fn filters<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayFilters>,
                T::Error: ::std::fmt::Display,
            {
                self.filters = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filters: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn identity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayIdentity>>,
                T::Error: ::std::fmt::Display,
            {
                self.identity = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for identity: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn precedence<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayPrecedence>,
                T::Error: ::std::fmt::Display,
            {
                self.precedence = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for precedence: {e}"));
                self
            }
            pub fn read_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayReadOnly>>,
                T::Error: ::std::fmt::Display,
            {
                self.read_only = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for read_only: {e}"));
                self
            }
            pub fn rule_settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.rule_settings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rule_settings: {e}"));
                self
            }
            pub fn schedule<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySchedule>>,
                T::Error: ::std::fmt::Display,
            {
                self.schedule = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for schedule: {e}"));
                self
            }
            pub fn sharable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySharable>>,
                T::Error: ::std::fmt::Display,
            {
                self.sharable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sharable: {e}"));
                self
            }
            pub fn source_account<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySourceAccount>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source_account = value.try_into().map_err(|e| {
                    format!("error converting supplied value for source_account: {e}")
                });
                self
            }
            pub fn traffic<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayTraffic>,
                T::Error: ::std::fmt::Display,
            {
                self.traffic = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for traffic: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for version: {e}"));
                self
            }
            pub fn warning_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayWarningStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.warning_status = value.try_into().map_err(|e| {
                    format!("error converting supplied value for warning_status: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRules> for super::ZeroTrustGatewayRules {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRules,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    description: value.description?,
                    device_posture: value.device_posture?,
                    enabled: value.enabled?,
                    expiration: value.expiration?,
                    filters: value.filters?,
                    id: value.id?,
                    identity: value.identity?,
                    name: value.name?,
                    precedence: value.precedence?,
                    read_only: value.read_only?,
                    rule_settings: value.rule_settings?,
                    schedule: value.schedule?,
                    sharable: value.sharable?,
                    source_account: value.source_account?,
                    traffic: value.traffic?,
                    updated_at: value.updated_at?,
                    version: value.version?,
                    warning_status: value.warning_status?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRules> for ZeroTrustGatewayRules {
            fn from(value: super::ZeroTrustGatewayRules) -> Self {
                Self {
                    action: Ok(value.action),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    description: Ok(value.description),
                    device_posture: Ok(value.device_posture),
                    enabled: Ok(value.enabled),
                    expiration: Ok(value.expiration),
                    filters: Ok(value.filters),
                    id: Ok(value.id),
                    identity: Ok(value.identity),
                    name: Ok(value.name),
                    precedence: Ok(value.precedence),
                    read_only: Ok(value.read_only),
                    rule_settings: Ok(value.rule_settings),
                    schedule: Ok(value.schedule),
                    sharable: Ok(value.sharable),
                    source_account: Ok(value.source_account),
                    traffic: Ok(value.traffic),
                    updated_at: Ok(value.updated_at),
                    version: Ok(value.version),
                    warning_status: Ok(value.warning_status),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRulesComponentsSchemasResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayRules>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayRulesComponentsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewayRulesComponentsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayRules>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRulesComponentsSchemasResponseCollection>
            for super::ZeroTrustGatewayRulesComponentsSchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRulesComponentsSchemasResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRulesComponentsSchemasResponseCollection>
            for ZeroTrustGatewayRulesComponentsSchemasResponseCollection
        {
            fn from(
                value: super::ZeroTrustGatewayRulesComponentsSchemasResponseCollection,
            ) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody {
            action: ::std::result::Result<super::ZeroTrustGatewayAction, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasDescription>,
                ::std::string::String,
            >,
            device_posture: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDevicePosture>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEnabled>,
                ::std::string::String,
            >,
            expiration: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayExpiration>,
                ::std::string::String,
            >,
            filters: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayFilters>,
                ::std::string::String,
            >,
            identity: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIdentity>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayComponentsSchemasName,
                ::std::string::String,
            >,
            precedence: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPrecedence>,
                ::std::string::String,
            >,
            rule_settings: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettings>,
                ::std::string::String,
            >,
            schedule: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchedule>,
                ::std::string::String,
            >,
            traffic: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayTraffic>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                    description: Ok(Default::default()),
                    device_posture: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    expiration: Ok(Default::default()),
                    filters: Ok(Default::default()),
                    identity: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    precedence: Ok(Default::default()),
                    rule_settings: Ok(Default::default()),
                    schedule: Ok(Default::default()),
                    traffic: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn device_posture<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDevicePosture>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.device_posture = value.try_into().map_err(|e| {
                    format!("error converting supplied value for device_posture: {e}")
                });
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn expiration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayExpiration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.expiration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expiration: {e}"));
                self
            }
            pub fn filters<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayFilters>>,
                T::Error: ::std::fmt::Display,
            {
                self.filters = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filters: {e}"));
                self
            }
            pub fn identity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayIdentity>>,
                T::Error: ::std::fmt::Display,
            {
                self.identity = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for identity: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn precedence<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayPrecedence>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.precedence = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for precedence: {e}"));
                self
            }
            pub fn rule_settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.rule_settings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rule_settings: {e}"));
                self
            }
            pub fn schedule<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySchedule>>,
                T::Error: ::std::fmt::Display,
            {
                self.schedule = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for schedule: {e}"));
                self
            }
            pub fn traffic<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayTraffic>>,
                T::Error: ::std::fmt::Display,
            {
                self.traffic = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for traffic: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody>
            for super::ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    description: value.description?,
                    device_posture: value.device_posture?,
                    enabled: value.enabled?,
                    expiration: value.expiration?,
                    filters: value.filters?,
                    identity: value.identity?,
                    name: value.name?,
                    precedence: value.precedence?,
                    rule_settings: value.rule_settings?,
                    schedule: value.schedule?,
                    traffic: value.traffic?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody>
            for ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody
        {
            fn from(value: super::ZeroTrustGatewayRulesCreateZeroTrustGatewayRuleBody) -> Self {
                Self {
                    action: Ok(value.action),
                    description: Ok(value.description),
                    device_posture: Ok(value.device_posture),
                    enabled: Ok(value.enabled),
                    expiration: Ok(value.expiration),
                    filters: Ok(value.filters),
                    identity: Ok(value.identity),
                    name: Ok(value.name),
                    precedence: Ok(value.precedence),
                    rule_settings: Ok(value.rule_settings),
                    schedule: Ok(value.schedule),
                    traffic: Ok(value.traffic),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody {
            action: ::std::result::Result<super::ZeroTrustGatewayAction, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasDescription>,
                ::std::string::String,
            >,
            device_posture: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDevicePosture>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayEnabled>,
                ::std::string::String,
            >,
            expiration: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayExpiration>,
                ::std::string::String,
            >,
            filters: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayFilters>,
                ::std::string::String,
            >,
            identity: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayIdentity>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::ZeroTrustGatewayComponentsSchemasName,
                ::std::string::String,
            >,
            precedence: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPrecedence>,
                ::std::string::String,
            >,
            rule_settings: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayRuleSettings>,
                ::std::string::String,
            >,
            schedule: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchedule>,
                ::std::string::String,
            >,
            traffic: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayTraffic>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                    description: Ok(Default::default()),
                    device_posture: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    expiration: Ok(Default::default()),
                    filters: Ok(Default::default()),
                    identity: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    precedence: Ok(Default::default()),
                    rule_settings: Ok(Default::default()),
                    schedule: Ok(Default::default()),
                    traffic: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn device_posture<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDevicePosture>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.device_posture = value.try_into().map_err(|e| {
                    format!("error converting supplied value for device_posture: {e}")
                });
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn expiration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayExpiration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.expiration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expiration: {e}"));
                self
            }
            pub fn filters<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayFilters>>,
                T::Error: ::std::fmt::Display,
            {
                self.filters = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filters: {e}"));
                self
            }
            pub fn identity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayIdentity>>,
                T::Error: ::std::fmt::Display,
            {
                self.identity = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for identity: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn precedence<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayPrecedence>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.precedence = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for precedence: {e}"));
                self
            }
            pub fn rule_settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayRuleSettings>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.rule_settings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rule_settings: {e}"));
                self
            }
            pub fn schedule<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewaySchedule>>,
                T::Error: ::std::fmt::Display,
            {
                self.schedule = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for schedule: {e}"));
                self
            }
            pub fn traffic<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayTraffic>>,
                T::Error: ::std::fmt::Display,
            {
                self.traffic = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for traffic: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody>
            for super::ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    description: value.description?,
                    device_posture: value.device_posture?,
                    enabled: value.enabled?,
                    expiration: value.expiration?,
                    filters: value.filters?,
                    identity: value.identity?,
                    name: value.name?,
                    precedence: value.precedence?,
                    rule_settings: value.rule_settings?,
                    schedule: value.schedule?,
                    traffic: value.traffic?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody>
            for ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody
        {
            fn from(value: super::ZeroTrustGatewayRulesUpdateZeroTrustGatewayRuleBody) -> Self {
                Self {
                    action: Ok(value.action),
                    description: Ok(value.description),
                    device_posture: Ok(value.device_posture),
                    enabled: Ok(value.enabled),
                    expiration: Ok(value.expiration),
                    filters: Ok(value.filters),
                    identity: Ok(value.identity),
                    name: Ok(value.name),
                    precedence: Ok(value.precedence),
                    rule_settings: Ok(value.rule_settings),
                    schedule: Ok(value.schedule),
                    traffic: Ok(value.traffic),
                }
            }
        }

    ///Specify whether to enable the sandbox.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify whether to enable the sandbox.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Specify whether to enable the sandbox.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "fallback_action": {
    ///      "description": "Specify the action to take when the system cannot
    /// scan the file.",
    ///      "type": "string",
    ///      "enum": [
    ///        "allow",
    ///        "block"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySandbox(pub ::std::option::Option<ZeroTrustGatewaySandboxInner>);

    impl ::std::ops::Deref for ZeroTrustGatewaySandbox {
        type Target = ::std::option::Option<ZeroTrustGatewaySandboxInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewaySandboxInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySandbox>
        for ::std::option::Option<ZeroTrustGatewaySandboxInner>
    {
        fn from(value: ZeroTrustGatewaySandbox) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewaySandboxInner>>
        for ZeroTrustGatewaySandbox
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewaySandboxInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySandboxInner {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            fallback_action: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySandboxInnerFallbackAction>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewaySandboxInner {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    fallback_action: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewaySandboxInner {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn fallback_action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySandboxInnerFallbackAction>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.fallback_action = value.try_into().map_err(|e| {
                    format!("error converting supplied value for fallback_action: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySandboxInner> for super::ZeroTrustGatewaySandboxInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySandboxInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    fallback_action: value.fallback_action?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySandboxInner> for ZeroTrustGatewaySandboxInner {
            fn from(value: super::ZeroTrustGatewaySandboxInner) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    fallback_action: Ok(value.fallback_action),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZeroTrustGatewaySandboxInnerFallbackAction {
        #[serde(rename = "allow")]
        Allow,
        #[serde(rename = "block")]
        Block,
    }

    impl ::std::fmt::Display for ZeroTrustGatewaySandboxInnerFallbackAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Allow => f.write_str("allow"),
                Self::Block => f.write_str("block"),
            }
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewaySandboxInnerFallbackAction {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            match value {
                "allow" => Ok(Self::Allow),
                "block" => Ok(Self::Block),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewaySandboxInnerFallbackAction {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewaySandboxInnerFallbackAction {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Defines the schedule for activating DNS policies. Settable only for
    /// `dns` and `dns_resolver` rules.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the schedule for activating DNS policies.
    /// Settable only for `dns` and `dns_resolver` rules.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "fri": {
    ///      "description": "Specify the time intervals when the rule is active
    /// on Fridays, in the increasing order from 00:00-24:00.  If this parameter
    /// omitted, the rule is deactivated on Fridays. API returns a formatted
    /// version of this string, which may cause Terraform drift if a unformatted
    /// value is used.",
    ///      "examples": [
    ///        "08:00-12:30,13:30-17:00"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "mon": {
    ///      "description": "Specify the time intervals when the rule is active
    /// on Mondays, in the increasing order from 00:00-24:00(capped at maximum
    /// of 6 time splits). If this parameter omitted, the rule is deactivated on
    /// Mondays. API returns a formatted version of this string, which may cause
    /// Terraform drift if a unformatted value is used.",
    ///      "examples": [
    ///        "08:00-12:30,13:30-17:00"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "sat": {
    ///      "description": "Specify the time intervals when the rule is active
    /// on Saturdays, in the increasing order from 00:00-24:00.  If this
    /// parameter omitted, the rule is deactivated on Saturdays. API returns a
    /// formatted version of this string, which may cause Terraform drift if a
    /// unformatted value is used.",
    ///      "examples": [
    ///        "08:00-12:30,13:30-17:00"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "sun": {
    ///      "description": "Specify the time intervals when the rule is active
    /// on Sundays, in the increasing order from 00:00-24:00. If this parameter
    /// omitted, the rule is deactivated on Sundays. API returns a formatted
    /// version of this string, which may cause Terraform drift if a unformatted
    /// value is used.",
    ///      "examples": [
    ///        "08:00-12:30,13:30-17:00"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "thu": {
    ///      "description": "Specify the time intervals when the rule is active
    /// on Thursdays, in the increasing order from 00:00-24:00. If this
    /// parameter omitted, the rule is deactivated on Thursdays. API returns a
    /// formatted version of this string, which may cause Terraform drift if a
    /// unformatted value is used.",
    ///      "examples": [
    ///        "08:00-12:30,13:30-17:00"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "time_zone": {
    ///      "description": "Specify the time zone for rule evaluation. When a [valid time zone city name](https://en.wikipedia.org/wiki/List_of_tz_database_time_zones#List) is provided, Gateway always uses the current time for that time zone. When this parameter is omitted, Gateway uses the time zone determined from the user's IP address. Colo time zone is used when the user's IP address does not resolve to a location.",
    ///      "examples": [
    ///        "America/New York"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "tue": {
    ///      "description": "Specify the time intervals when the rule is active
    /// on Tuesdays, in the increasing order from 00:00-24:00. If this parameter
    /// omitted, the rule is deactivated on Tuesdays. API returns a formatted
    /// version of this string, which may cause Terraform drift if a unformatted
    /// value is used.",
    ///      "examples": [
    ///        "08:00-12:30,13:30-17:00"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "wed": {
    ///      "description": "Specify the time intervals when the rule is active
    /// on Wednesdays, in the increasing order from 00:00-24:00. If this
    /// parameter omitted, the rule is deactivated on Wednesdays. API returns a
    /// formatted version of this string, which may cause Terraform drift if a
    /// unformatted value is used.",
    ///      "examples": [
    ///        "08:00-12:30,13:30-17:00"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySchedule(pub ::std::option::Option<ZeroTrustGatewayScheduleInner>);

    impl ::std::ops::Deref for ZeroTrustGatewaySchedule {
        type Target = ::std::option::Option<ZeroTrustGatewayScheduleInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayScheduleInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySchedule>
        for ::std::option::Option<ZeroTrustGatewayScheduleInner>
    {
        fn from(value: ZeroTrustGatewaySchedule) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayScheduleInner>>
        for ZeroTrustGatewaySchedule
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayScheduleInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayScheduleInner {
            fri: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            mon: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            sat: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            sun: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            thu: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            time_zone: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            tue: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            wed: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewayScheduleInner {
            fn default() -> Self {
                Self {
                    fri: Ok(Default::default()),
                    mon: Ok(Default::default()),
                    sat: Ok(Default::default()),
                    sun: Ok(Default::default()),
                    thu: Ok(Default::default()),
                    time_zone: Ok(Default::default()),
                    tue: Ok(Default::default()),
                    wed: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayScheduleInner {
            pub fn fri<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.fri = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fri: {e}"));
                self
            }
            pub fn mon<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.mon = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mon: {e}"));
                self
            }
            pub fn sat<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.sat = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sat: {e}"));
                self
            }
            pub fn sun<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.sun = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sun: {e}"));
                self
            }
            pub fn thu<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.thu = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for thu: {e}"));
                self
            }
            pub fn time_zone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.time_zone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for time_zone: {e}"));
                self
            }
            pub fn tue<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.tue = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tue: {e}"));
                self
            }
            pub fn wed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.wed = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for wed: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayScheduleInner>
            for super::ZeroTrustGatewayScheduleInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayScheduleInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    fri: value.fri?,
                    mon: value.mon?,
                    sat: value.sat?,
                    sun: value.sun?,
                    thu: value.thu?,
                    time_zone: value.time_zone?,
                    tue: value.tue?,
                    wed: value.wed?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayScheduleInner> for ZeroTrustGatewayScheduleInner {
            fn from(value: super::ZeroTrustGatewayScheduleInner) -> Self {
                Self {
                    fri: Ok(value.fri),
                    mon: Ok(value.mon),
                    sat: Ok(value.sat),
                    sun: Ok(value.sun),
                    thu: Ok(value.thu),
                    time_zone: Ok(value.time_zone),
                    tue: Ok(value.tue),
                    wed: Ok(value.wed),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySchemasDescription(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewaySchemasDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySchemasDescription> for ::std::string::String {
        fn from(value: ZeroTrustGatewaySchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewaySchemasDescription {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewaySchemasDescription {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewaySchemasDescription {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySchemasResponseCollection {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayLists>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewaySchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewaySchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayLists>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayResultInfo>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySchemasResponseCollection>
            for super::ZeroTrustGatewaySchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySchemasResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySchemasResponseCollection>
            for ZeroTrustGatewaySchemasResponseCollection
        {
            fn from(value: super::ZeroTrustGatewaySchemasResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySchemasSingleResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayLocations>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewaySchemasSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewaySchemasSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayLocations>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySchemasSingleResponse>
            for super::ZeroTrustGatewaySchemasSingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySchemasSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySchemasSingleResponse>
            for ZeroTrustGatewaySchemasSingleResponse
        {
            fn from(value: super::ZeroTrustGatewaySchemasSingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySchemasSubdomain(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewaySchemasSubdomain {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySchemasSubdomain> for ::std::string::String {
        fn from(value: ZeroTrustGatewaySchemasSubdomain) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewaySchemasSubdomain {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewaySchemasSubdomain {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewaySchemasSubdomain {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Identify the API resource with a UUID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identify the API resource with a UUID.",
    ///  "examples": [
    ///    "f174e90a-fafe-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySchemasUuid(::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewaySchemasUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySchemasUuid> for ::std::string::String {
        fn from(value: ZeroTrustGatewaySchemasUuid) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewaySchemasUuid {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewaySchemasUuid {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZeroTrustGatewaySchemasUuid {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewaySchemasUuid {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZeroTrustGatewaySchemasUuid {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zero::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySettings {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            public_key: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayPublicKey>,
                ::std::string::String,
            >,
            seed_id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewaySettings {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    public_key: Ok(Default::default()),
                    seed_id: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewaySettings {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn public_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayPublicKey>>,
                T::Error: ::std::fmt::Display,
            {
                self.public_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for public_key: {e}"));
                self
            }
            pub fn seed_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZeroTrustGatewayAuditSshSettingsComponentsSchemasUuid,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.seed_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for seed_id: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySettings> for super::ZeroTrustGatewaySettings {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    public_key: value.public_key?,
                    seed_id: value.seed_id?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySettings> for ZeroTrustGatewaySettings {
            fn from(value: super::ZeroTrustGatewaySettings) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    public_key: Ok(value.public_key),
                    seed_id: Ok(value.seed_id),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

    ///Indicate that this rule is sharable via the Orgs API.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate that this rule is sharable via the Orgs API.",
    ///  "readOnly": true,
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySharable(pub bool);

    impl ::std::ops::Deref for ZeroTrustGatewaySharable {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySharable> for bool {
        fn from(value: ZeroTrustGatewaySharable) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZeroTrustGatewaySharable {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewaySharable {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewaySharable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewaySharable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewaySharable {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySingleResponse {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCertificates>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewaySingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewaySingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCertificates>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySingleResponse>
            for super::ZeroTrustGatewaySingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySingleResponse>
            for ZeroTrustGatewaySingleResponse
        {
            fn from(value: super::ZeroTrustGatewaySingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySingleResponseWithListItems {
            errors: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZeroTrustGatewayMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySingleResponseWithListItemsResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewaySingleResponseWithListItems {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZeroTrustGatewaySingleResponseWithListItems {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySingleResponseWithListItemsResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySingleResponseWithListItems>
            for super::ZeroTrustGatewaySingleResponseWithListItems
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySingleResponseWithListItems,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySingleResponseWithListItems>
            for ZeroTrustGatewaySingleResponseWithListItems
        {
            fn from(value: super::ZeroTrustGatewaySingleResponseWithListItems) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySingleResponseWithListItemsResult {
            created_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasUuid>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayItems>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayName>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewaySchemasType>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewaySingleResponseWithListItemsResult {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    items: Ok(Default::default()),
                    name: Ok(Default::default()),
                    type_: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewaySingleResponseWithListItemsResult {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasUuid>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayItems>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewaySchemasType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayReadOnlyTimestamp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySingleResponseWithListItemsResult>
            for super::ZeroTrustGatewaySingleResponseWithListItemsResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySingleResponseWithListItemsResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    description: value.description?,
                    id: value.id?,
                    items: value.items?,
                    name: value.name?,
                    type_: value.type_?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySingleResponseWithListItemsResult>
            for ZeroTrustGatewaySingleResponseWithListItemsResult
        {
            fn from(value: super::ZeroTrustGatewaySingleResponseWithListItemsResult) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    items: Ok(value.items),
                    name: Ok(value.name),
                    type_: Ok(value.type_),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySlug(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewaySlug {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySlug> for ::std::string::String {
        fn from(value: ZeroTrustGatewaySlug) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewaySlug {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewaySlug {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewaySlug {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewaySubcategory {
            beta: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayBeta>,
                ::std::string::String,
            >,
            class: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayClass>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayId>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayCategoriesComponentsSchemasName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustGatewaySubcategory {
            fn default() -> Self {
                Self {
                    beta: Ok(Default::default()),
                    class: Ok(Default::default()),
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewaySubcategory {
            pub fn beta<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayBeta>>,
                T::Error: ::std::fmt::Display,
            {
                self.beta = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for beta: {e}"));
                self
            }
            pub fn class<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayClass>>,
                T::Error: ::std::fmt::Display,
            {
                self.class = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for class: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayComponentsSchemasDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZeroTrustGatewayId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayCategoriesComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewaySubcategory> for super::ZeroTrustGatewaySubcategory {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewaySubcategory,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    beta: value.beta?,
                    class: value.class?,
                    description: value.description?,
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewaySubcategory> for ZeroTrustGatewaySubcategory {
            fn from(value: super::ZeroTrustGatewaySubcategory) -> Self {
                Self {
                    beta: Ok(value.beta),
                    class: Ok(value.class),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewaySubdomain(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewaySubdomain {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewaySubdomain> for ::std::string::String {
        fn from(value: ZeroTrustGatewaySubdomain) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewaySubdomain {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewaySubdomain {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewaySubdomain {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ZeroTrustGatewayTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for ZeroTrustGatewayTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: ZeroTrustGatewayTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for ZeroTrustGatewayTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Specify whether to inspect encrypted HTTP traffic.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify whether to inspect encrypted HTTP traffic.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "Specify whether to inspect encrypted HTTP
    /// traffic.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayTlsSettings(
        pub ::std::option::Option<ZeroTrustGatewayTlsSettingsInner>,
    );

    impl ::std::ops::Deref for ZeroTrustGatewayTlsSettings {
        type Target = ::std::option::Option<ZeroTrustGatewayTlsSettingsInner>;
        fn deref(&self) -> &::std::option::Option<ZeroTrustGatewayTlsSettingsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayTlsSettings>
        for ::std::option::Option<ZeroTrustGatewayTlsSettingsInner>
    {
        fn from(value: ZeroTrustGatewayTlsSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<ZeroTrustGatewayTlsSettingsInner>>
        for ZeroTrustGatewayTlsSettings
    {
        fn from(value: ::std::option::Option<ZeroTrustGatewayTlsSettingsInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustGatewayTlsSettingsInner {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustGatewayTlsSettingsInner {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustGatewayTlsSettingsInner {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustGatewayTlsSettingsInner>
            for super::ZeroTrustGatewayTlsSettingsInner
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustGatewayTlsSettingsInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustGatewayTlsSettingsInner>
            for ZeroTrustGatewayTlsSettingsInner
        {
            fn from(value: super::ZeroTrustGatewayTlsSettingsInner) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayTraffic(pub ::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayTraffic {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayTraffic> for ::std::string::String {
        fn from(value: ZeroTrustGatewayTraffic) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for ZeroTrustGatewayTraffic {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayTraffic {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayTraffic {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Contains the ids of the unapproved applications.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contains the ids of the unapproved applications.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "integer"
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayUnapprovedApps(pub ::std::vec::Vec<i64>);

    impl ::std::ops::Deref for ZeroTrustGatewayUnapprovedApps {
        type Target = ::std::vec::Vec<i64>;
        fn deref(&self) -> &::std::vec::Vec<i64> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayUnapprovedApps> for ::std::vec::Vec<i64> {
        fn from(value: ZeroTrustGatewayUnapprovedApps) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<i64>> for ZeroTrustGatewayUnapprovedApps {
        fn from(value: ::std::vec::Vec<i64>) -> Self {
            Self(value)
        }
    }

    ///Identify the certificate with a UUID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identify the certificate with a UUID.",
    ///  "examples": [
    ///    "f174e90a-fafe-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayUuid(::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayUuid> for ::std::string::String {
        fn from(value: ZeroTrustGatewayUuid) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayUuid {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayUuid {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZeroTrustGatewayUuid {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZeroTrustGatewayUuid {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZeroTrustGatewayUuid {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zero::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Indicate the version number of the rule(read-only).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate the version number of the rule(read-only).",
    ///  "readOnly": true,
    ///  "examples": [
    ///    1
    ///  ],
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayVersion(pub i64);

    impl ::std::ops::Deref for ZeroTrustGatewayVersion {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayVersion> for i64 {
        fn from(value: ZeroTrustGatewayVersion) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ZeroTrustGatewayVersion {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayVersion {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayVersion {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZeroTrustGatewayVersion {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZeroTrustGatewayVersion {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Indicate a warning for a misconfigured rule, if any.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicate a warning for a misconfigured rule, if any.",
    ///  "readOnly": true,
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZeroTrustGatewayWarningStatus(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for ZeroTrustGatewayWarningStatus {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayWarningStatus>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: ZeroTrustGatewayWarningStatus) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustListsPatchZeroTrustListBody {
            append: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayItemsInput>,
                ::std::string::String,
            >,
            remove: ::std::result::Result<
                ::std::vec::Vec<super::ZeroTrustGatewayValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustListsPatchZeroTrustListBody {
            fn default() -> Self {
                Self {
                    append: Ok(Default::default()),
                    remove: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustListsPatchZeroTrustListBody {
            pub fn append<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayItemsInput>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.append = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for append: {e}"));
                self
            }
            pub fn remove<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ZeroTrustGatewayValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.remove = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for remove: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustListsPatchZeroTrustListBody>
            for super::ZeroTrustListsPatchZeroTrustListBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustListsPatchZeroTrustListBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    append: value.append?,
                    remove: value.remove?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustListsPatchZeroTrustListBody>
            for ZeroTrustListsPatchZeroTrustListBody
        {
            fn from(value: super::ZeroTrustListsPatchZeroTrustListBody) -> Self {
                Self {
                    append: Ok(value.append),
                    remove: Ok(value.remove),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustListsUpdateZeroTrustListBody {
            description: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayDescription>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::option::Option<super::ZeroTrustGatewayItemsInput>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::ZeroTrustGatewayName, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustListsUpdateZeroTrustListBody {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    items: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl ZeroTrustListsUpdateZeroTrustListBody {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZeroTrustGatewayItemsInput>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustListsUpdateZeroTrustListBody>
            for super::ZeroTrustListsUpdateZeroTrustListBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustListsUpdateZeroTrustListBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    items: value.items?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustListsUpdateZeroTrustListBody>
            for ZeroTrustListsUpdateZeroTrustListBody
        {
            fn from(value: super::ZeroTrustListsUpdateZeroTrustListBody) -> Self {
                Self {
                    description: Ok(value.description),
                    items: Ok(value.items),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustNetworksRouteHostnameCreateBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelHostnameComment>,
                ::std::string::String,
            >,
            hostname: ::std::result::Result<
                ::std::option::Option<super::TunnelHostname>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelComponentsSchemasTunnelId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustNetworksRouteHostnameCreateBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    hostname: Ok(Default::default()),
                    tunnel_id: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustNetworksRouteHostnameCreateBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelHostnameComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn hostname<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelHostname>>,
                T::Error: ::std::fmt::Display,
            {
                self.hostname = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostname: {e}"));
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelComponentsSchemasTunnelId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustNetworksRouteHostnameCreateBody>
            for super::ZeroTrustNetworksRouteHostnameCreateBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustNetworksRouteHostnameCreateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    hostname: value.hostname?,
                    tunnel_id: value.tunnel_id?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustNetworksRouteHostnameCreateBody>
            for ZeroTrustNetworksRouteHostnameCreateBody
        {
            fn from(value: super::ZeroTrustNetworksRouteHostnameCreateBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    hostname: Ok(value.hostname),
                    tunnel_id: Ok(value.tunnel_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustNetworksRouteHostnameUpdateBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelHostnameComment>,
                ::std::string::String,
            >,
            hostname: ::std::result::Result<
                ::std::option::Option<super::TunnelHostname>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelComponentsSchemasTunnelId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustNetworksRouteHostnameUpdateBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    hostname: Ok(Default::default()),
                    tunnel_id: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustNetworksRouteHostnameUpdateBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelHostnameComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn hostname<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelHostname>>,
                T::Error: ::std::fmt::Display,
            {
                self.hostname = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostname: {e}"));
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelComponentsSchemasTunnelId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustNetworksRouteHostnameUpdateBody>
            for super::ZeroTrustNetworksRouteHostnameUpdateBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustNetworksRouteHostnameUpdateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    hostname: value.hostname?,
                    tunnel_id: value.tunnel_id?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustNetworksRouteHostnameUpdateBody>
            for ZeroTrustNetworksRouteHostnameUpdateBody
        {
            fn from(value: super::ZeroTrustNetworksRouteHostnameUpdateBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    hostname: Ok(value.hostname),
                    tunnel_id: Ok(value.tunnel_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustNetworksSubnetCreateWarpBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetComment>,
                ::std::string::String,
            >,
            is_default_network: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetIsDefaultNetwork>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::TunnelSubnetName, ::std::string::String>,
            network: ::std::result::Result<super::TunnelSubnetIpNetwork, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustNetworksSubnetCreateWarpBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    is_default_network: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    network: Err("no value supplied for network".to_string()),
                }
            }
        }

        impl ZeroTrustNetworksSubnetCreateWarpBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn is_default_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelSubnetIsDefaultNetwork>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.is_default_network = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_default_network: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSubnetName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSubnetIpNetwork>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustNetworksSubnetCreateWarpBody>
            for super::ZeroTrustNetworksSubnetCreateWarpBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustNetworksSubnetCreateWarpBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                    network: value.network?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustNetworksSubnetCreateWarpBody>
            for ZeroTrustNetworksSubnetCreateWarpBody
        {
            fn from(value: super::ZeroTrustNetworksSubnetCreateWarpBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                    network: Ok(value.network),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustNetworksSubnetUpdateCloudflareSourceBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetComment>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetName>,
                ::std::string::String,
            >,
            network: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetIpNetwork>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustNetworksSubnetUpdateCloudflareSourceBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    name: Ok(Default::default()),
                    network: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustNetworksSubnetUpdateCloudflareSourceBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetIpNetwork>>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustNetworksSubnetUpdateCloudflareSourceBody>
            for super::ZeroTrustNetworksSubnetUpdateCloudflareSourceBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustNetworksSubnetUpdateCloudflareSourceBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    name: value.name?,
                    network: value.network?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustNetworksSubnetUpdateCloudflareSourceBody>
            for ZeroTrustNetworksSubnetUpdateCloudflareSourceBody
        {
            fn from(value: super::ZeroTrustNetworksSubnetUpdateCloudflareSourceBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    name: Ok(value.name),
                    network: Ok(value.network),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustNetworksSubnetUpdateWarpBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetComment>,
                ::std::string::String,
            >,
            is_default_network: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetIsDefaultNetwork>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetName>,
                ::std::string::String,
            >,
            network: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetIpNetwork>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustNetworksSubnetUpdateWarpBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    is_default_network: Ok(Default::default()),
                    name: Ok(Default::default()),
                    network: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustNetworksSubnetUpdateWarpBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn is_default_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelSubnetIsDefaultNetwork>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.is_default_network = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_default_network: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetIpNetwork>>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustNetworksSubnetUpdateWarpBody>
            for super::ZeroTrustNetworksSubnetUpdateWarpBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustNetworksSubnetUpdateWarpBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                    network: value.network?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustNetworksSubnetUpdateWarpBody>
            for ZeroTrustNetworksSubnetUpdateWarpBody
        {
            fn from(value: super::ZeroTrustNetworksSubnetUpdateWarpBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                    network: Ok(value.network),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody {
            allow_authenticate_via_warp: ::std::result::Result<
                ::std::option::Option<super::AccessAllowAuthenticateViaWarp>,
                ::std::string::String,
            >,
            auth_domain: ::std::result::Result<super::AccessAuthDomain, ::std::string::String>,
            auto_redirect_to_identity: ::std::result::Result<
                ::std::option::Option<super::AccessAutoRedirectToIdentity>,
                ::std::string::String,
            >,
            deny_unmatched_requests: ::std::result::Result<
                ::std::option::Option<super::AccessDenyUnmatchedRequests>,
                ::std::string::String,
            >,
            deny_unmatched_requests_exempted_zone_names: ::std::result::Result<
                ::std::option::Option<super::AccessDenyUnmatchedRequestsExemptedZoneNames>,
                ::std::string::String,
            >,
            is_ui_read_only: ::std::result::Result<
                ::std::option::Option<super::AccessIsUiReadOnly>,
                ::std::string::String,
            >,
            login_design: ::std::result::Result<
                ::std::option::Option<super::AccessLoginDesign>,
                ::std::string::String,
            >,
            mfa_config: ::std::result::Result<
                ::std::option::Option<super::AccessOrgMfaConfig>,
                ::std::string::String,
            >,
            mfa_configuration_allowed: ::std::result::Result<
                ::std::option::Option<super::AccessMfaConfigurationAllowed>,
                ::std::string::String,
            >,
            mfa_required_for_all_apps: ::std::result::Result<
                ::std::option::Option<super::AccessMfaRequiredForAllApps>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::AccessName, ::std::string::String>,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::AccessSessionDuration>,
                ::std::string::String,
            >,
            ui_read_only_toggle_reason: ::std::result::Result<
                ::std::option::Option<super::AccessUiReadOnlyToggleReason>,
                ::std::string::String,
            >,
            user_seat_expiration_inactive_time: ::std::result::Result<
                ::std::option::Option<super::AccessUserSeatExpirationInactiveTime>,
                ::std::string::String,
            >,
            warp_auth_session_duration: ::std::result::Result<
                ::std::option::Option<super::AccessWarpAuthSessionDuration>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody {
            fn default() -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(Default::default()),
                    auth_domain: Err("no value supplied for auth_domain".to_string()),
                    auto_redirect_to_identity: Ok(Default::default()),
                    deny_unmatched_requests: Ok(Default::default()),
                    deny_unmatched_requests_exempted_zone_names: Ok(Default::default()),
                    is_ui_read_only: Ok(Default::default()),
                    login_design: Ok(Default::default()),
                    mfa_config: Ok(Default::default()),
                    mfa_configuration_allowed: Ok(Default::default()),
                    mfa_required_for_all_apps: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    session_duration: Ok(Default::default()),
                    ui_read_only_toggle_reason: Ok(Default::default()),
                    user_seat_expiration_inactive_time: Ok(Default::default()),
                    warp_auth_session_duration: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody {
            pub fn allow_authenticate_via_warp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessAllowAuthenticateViaWarp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.allow_authenticate_via_warp = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_authenticate_via_warp: {e}")
                });
                self
            }
            pub fn auth_domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AccessAuthDomain>,
                T::Error: ::std::fmt::Display,
            {
                self.auth_domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for auth_domain: {e}"));
                self
            }
            pub fn auto_redirect_to_identity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessAutoRedirectToIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.auto_redirect_to_identity = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auto_redirect_to_identity: {e}")
                });
                self
            }
            pub fn deny_unmatched_requests<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessDenyUnmatchedRequests>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.deny_unmatched_requests = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deny_unmatched_requests: {e}")
                });
                self
            }
            pub fn deny_unmatched_requests_exempted_zone_names<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessDenyUnmatchedRequestsExemptedZoneNames>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self . deny_unmatched_requests_exempted_zone_names = value . try_into () . map_err (| e | format ! ("error converting supplied value for deny_unmatched_requests_exempted_zone_names: {e}")) ;
                self
            }
            pub fn is_ui_read_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessIsUiReadOnly>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_ui_read_only = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_ui_read_only: {e}")
                });
                self
            }
            pub fn login_design<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessLoginDesign>>,
                T::Error: ::std::fmt::Display,
            {
                self.login_design = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for login_design: {e}"));
                self
            }
            pub fn mfa_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessOrgMfaConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.mfa_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mfa_config: {e}"));
                self
            }
            pub fn mfa_configuration_allowed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessMfaConfigurationAllowed>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mfa_configuration_allowed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mfa_configuration_allowed: {e}")
                });
                self
            }
            pub fn mfa_required_for_all_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessMfaRequiredForAllApps>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mfa_required_for_all_apps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mfa_required_for_all_apps: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AccessName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessSessionDuration>>,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn ui_read_only_toggle_reason<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessUiReadOnlyToggleReason>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ui_read_only_toggle_reason = value.try_into().map_err(|e| {
                    format!("error converting supplied value for ui_read_only_toggle_reason: {e}")
                });
                self
            }
            pub fn user_seat_expiration_inactive_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessUserSeatExpirationInactiveTime>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self . user_seat_expiration_inactive_time = value . try_into () . map_err (| e | format ! ("error converting supplied value for user_seat_expiration_inactive_time: {e}")) ;
                self
            }
            pub fn warp_auth_session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessWarpAuthSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.warp_auth_session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for warp_auth_session_duration: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody>
            for super::ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_authenticate_via_warp: value.allow_authenticate_via_warp?,
                    auth_domain: value.auth_domain?,
                    auto_redirect_to_identity: value.auto_redirect_to_identity?,
                    deny_unmatched_requests: value.deny_unmatched_requests?,
                    deny_unmatched_requests_exempted_zone_names: value
                        .deny_unmatched_requests_exempted_zone_names?,
                    is_ui_read_only: value.is_ui_read_only?,
                    login_design: value.login_design?,
                    mfa_config: value.mfa_config?,
                    mfa_configuration_allowed: value.mfa_configuration_allowed?,
                    mfa_required_for_all_apps: value.mfa_required_for_all_apps?,
                    name: value.name?,
                    session_duration: value.session_duration?,
                    ui_read_only_toggle_reason: value.ui_read_only_toggle_reason?,
                    user_seat_expiration_inactive_time: value.user_seat_expiration_inactive_time?,
                    warp_auth_session_duration: value.warp_auth_session_duration?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody>
            for ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody
        {
            fn from(
                value: super::ZeroTrustOrganizationCreateYourZeroTrustOrganizationBody,
            ) -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(value.allow_authenticate_via_warp),
                    auth_domain: Ok(value.auth_domain),
                    auto_redirect_to_identity: Ok(value.auto_redirect_to_identity),
                    deny_unmatched_requests: Ok(value.deny_unmatched_requests),
                    deny_unmatched_requests_exempted_zone_names: Ok(
                        value.deny_unmatched_requests_exempted_zone_names
                    ),
                    is_ui_read_only: Ok(value.is_ui_read_only),
                    login_design: Ok(value.login_design),
                    mfa_config: Ok(value.mfa_config),
                    mfa_configuration_allowed: Ok(value.mfa_configuration_allowed),
                    mfa_required_for_all_apps: Ok(value.mfa_required_for_all_apps),
                    name: Ok(value.name),
                    session_duration: Ok(value.session_duration),
                    ui_read_only_toggle_reason: Ok(value.ui_read_only_toggle_reason),
                    user_seat_expiration_inactive_time: Ok(value.user_seat_expiration_inactive_time),
                    warp_auth_session_duration: Ok(value.warp_auth_session_duration),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody {
            devices: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            email: ::std::result::Result<::std::string::String, ::std::string::String>,
            user_uid: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            warp_session_reauth:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody {
            fn default() -> Self {
                Self {
                    devices: Ok(Default::default()),
                    email: Err("no value supplied for email".to_string()),
                    user_uid: Ok(Default::default()),
                    warp_session_reauth: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody {
            pub fn devices<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.devices = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for devices: {e}"));
                self
            }
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for email: {e}"));
                self
            }
            pub fn user_uid<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.user_uid = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for user_uid: {e}"));
                self
            }
            pub fn warp_session_reauth<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.warp_session_reauth = value.try_into().map_err(|e| {
                    format!("error converting supplied value for warp_session_reauth: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody>
            for super::ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    devices: value.devices?,
                    email: value.email?,
                    user_uid: value.user_uid?,
                    warp_session_reauth: value.warp_session_reauth?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody>
            for ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody
        {
            fn from(value: super::ZeroTrustOrganizationRevokeAllAccessTokensForAUserBody) -> Self {
                Self {
                    devices: Ok(value.devices),
                    email: Ok(value.email),
                    user_uid: Ok(value.user_uid),
                    warp_session_reauth: Ok(value.warp_session_reauth),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody {
            allow_authenticate_via_warp: ::std::result::Result<
                ::std::option::Option<super::AccessAllowAuthenticateViaWarp>,
                ::std::string::String,
            >,
            auth_domain: ::std::result::Result<
                ::std::option::Option<super::AccessAuthDomain>,
                ::std::string::String,
            >,
            auto_redirect_to_identity: ::std::result::Result<
                ::std::option::Option<super::AccessAutoRedirectToIdentity>,
                ::std::string::String,
            >,
            custom_pages: ::std::result::Result<
                ::std::option::Option<super::AccessCustomPages>,
                ::std::string::String,
            >,
            deny_unmatched_requests: ::std::result::Result<
                ::std::option::Option<super::AccessDenyUnmatchedRequests>,
                ::std::string::String,
            >,
            deny_unmatched_requests_exempted_zone_names: ::std::result::Result<
                ::std::option::Option<super::AccessDenyUnmatchedRequestsExemptedZoneNames>,
                ::std::string::String,
            >,
            is_ui_read_only: ::std::result::Result<
                ::std::option::Option<super::AccessIsUiReadOnly>,
                ::std::string::String,
            >,
            login_design: ::std::result::Result<
                ::std::option::Option<super::AccessLoginDesign>,
                ::std::string::String,
            >,
            mfa_config: ::std::result::Result<
                ::std::option::Option<super::AccessOrgMfaConfig>,
                ::std::string::String,
            >,
            mfa_configuration_allowed: ::std::result::Result<
                ::std::option::Option<super::AccessMfaConfigurationAllowed>,
                ::std::string::String,
            >,
            mfa_required_for_all_apps: ::std::result::Result<
                ::std::option::Option<super::AccessMfaRequiredForAllApps>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::AccessName>,
                ::std::string::String,
            >,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::AccessSessionDuration>,
                ::std::string::String,
            >,
            ui_read_only_toggle_reason: ::std::result::Result<
                ::std::option::Option<super::AccessUiReadOnlyToggleReason>,
                ::std::string::String,
            >,
            user_seat_expiration_inactive_time: ::std::result::Result<
                ::std::option::Option<super::AccessUserSeatExpirationInactiveTime>,
                ::std::string::String,
            >,
            warp_auth_session_duration: ::std::result::Result<
                ::std::option::Option<super::AccessWarpAuthSessionDuration>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody {
            fn default() -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(Default::default()),
                    auth_domain: Ok(Default::default()),
                    auto_redirect_to_identity: Ok(Default::default()),
                    custom_pages: Ok(Default::default()),
                    deny_unmatched_requests: Ok(Default::default()),
                    deny_unmatched_requests_exempted_zone_names: Ok(Default::default()),
                    is_ui_read_only: Ok(Default::default()),
                    login_design: Ok(Default::default()),
                    mfa_config: Ok(Default::default()),
                    mfa_configuration_allowed: Ok(Default::default()),
                    mfa_required_for_all_apps: Ok(Default::default()),
                    name: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    ui_read_only_toggle_reason: Ok(Default::default()),
                    user_seat_expiration_inactive_time: Ok(Default::default()),
                    warp_auth_session_duration: Ok(Default::default()),
                }
            }
        }

        impl ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody {
            pub fn allow_authenticate_via_warp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessAllowAuthenticateViaWarp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.allow_authenticate_via_warp = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_authenticate_via_warp: {e}")
                });
                self
            }
            pub fn auth_domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessAuthDomain>>,
                T::Error: ::std::fmt::Display,
            {
                self.auth_domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for auth_domain: {e}"));
                self
            }
            pub fn auto_redirect_to_identity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessAutoRedirectToIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.auto_redirect_to_identity = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auto_redirect_to_identity: {e}")
                });
                self
            }
            pub fn custom_pages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessCustomPages>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_pages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for custom_pages: {e}"));
                self
            }
            pub fn deny_unmatched_requests<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessDenyUnmatchedRequests>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.deny_unmatched_requests = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deny_unmatched_requests: {e}")
                });
                self
            }
            pub fn deny_unmatched_requests_exempted_zone_names<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessDenyUnmatchedRequestsExemptedZoneNames>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self . deny_unmatched_requests_exempted_zone_names = value . try_into () . map_err (| e | format ! ("error converting supplied value for deny_unmatched_requests_exempted_zone_names: {e}")) ;
                self
            }
            pub fn is_ui_read_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessIsUiReadOnly>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_ui_read_only = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_ui_read_only: {e}")
                });
                self
            }
            pub fn login_design<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessLoginDesign>>,
                T::Error: ::std::fmt::Display,
            {
                self.login_design = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for login_design: {e}"));
                self
            }
            pub fn mfa_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessOrgMfaConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.mfa_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mfa_config: {e}"));
                self
            }
            pub fn mfa_configuration_allowed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessMfaConfigurationAllowed>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mfa_configuration_allowed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mfa_configuration_allowed: {e}")
                });
                self
            }
            pub fn mfa_required_for_all_apps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessMfaRequiredForAllApps>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mfa_required_for_all_apps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mfa_required_for_all_apps: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessSessionDuration>>,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn ui_read_only_toggle_reason<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessUiReadOnlyToggleReason>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ui_read_only_toggle_reason = value.try_into().map_err(|e| {
                    format!("error converting supplied value for ui_read_only_toggle_reason: {e}")
                });
                self
            }
            pub fn user_seat_expiration_inactive_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessUserSeatExpirationInactiveTime>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self . user_seat_expiration_inactive_time = value . try_into () . map_err (| e | format ! ("error converting supplied value for user_seat_expiration_inactive_time: {e}")) ;
                self
            }
            pub fn warp_auth_session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessWarpAuthSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.warp_auth_session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for warp_auth_session_duration: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody>
            for super::ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_authenticate_via_warp: value.allow_authenticate_via_warp?,
                    auth_domain: value.auth_domain?,
                    auto_redirect_to_identity: value.auto_redirect_to_identity?,
                    custom_pages: value.custom_pages?,
                    deny_unmatched_requests: value.deny_unmatched_requests?,
                    deny_unmatched_requests_exempted_zone_names: value
                        .deny_unmatched_requests_exempted_zone_names?,
                    is_ui_read_only: value.is_ui_read_only?,
                    login_design: value.login_design?,
                    mfa_config: value.mfa_config?,
                    mfa_configuration_allowed: value.mfa_configuration_allowed?,
                    mfa_required_for_all_apps: value.mfa_required_for_all_apps?,
                    name: value.name?,
                    session_duration: value.session_duration?,
                    ui_read_only_toggle_reason: value.ui_read_only_toggle_reason?,
                    user_seat_expiration_inactive_time: value.user_seat_expiration_inactive_time?,
                    warp_auth_session_duration: value.warp_auth_session_duration?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody>
            for ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody
        {
            fn from(
                value: super::ZeroTrustOrganizationUpdateYourZeroTrustOrganizationBody,
            ) -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(value.allow_authenticate_via_warp),
                    auth_domain: Ok(value.auth_domain),
                    auto_redirect_to_identity: Ok(value.auto_redirect_to_identity),
                    custom_pages: Ok(value.custom_pages),
                    deny_unmatched_requests: Ok(value.deny_unmatched_requests),
                    deny_unmatched_requests_exempted_zone_names: Ok(
                        value.deny_unmatched_requests_exempted_zone_names
                    ),
                    is_ui_read_only: Ok(value.is_ui_read_only),
                    login_design: Ok(value.login_design),
                    mfa_config: Ok(value.mfa_config),
                    mfa_configuration_allowed: Ok(value.mfa_configuration_allowed),
                    mfa_required_for_all_apps: Ok(value.mfa_required_for_all_apps),
                    name: Ok(value.name),
                    session_duration: Ok(value.session_duration),
                    ui_read_only_toggle_reason: Ok(value.ui_read_only_toggle_reason),
                    user_seat_expiration_inactive_time: Ok(value.user_seat_expiration_inactive_time),
                    warp_auth_session_duration: Ok(value.warp_auth_session_duration),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustOrganizationUpdateYourZeroTrustOrganizationDohSettingsBody {
            doh_jwt_duration: ::std::result::Result<
                ::std::option::Option<super::AccessDohJwtDuration>,
                ::std::string::String,
            >,
            service_token_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ZeroTrustOrganizationUpdateYourZeroTrustOrganizationDohSettingsBody {
            pub fn doh_jwt_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessDohJwtDuration>>,
                T::Error: ::std::fmt::Display,
            {
                self.doh_jwt_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for doh_jwt_duration: {e}")
                });
                self
            }
            pub fn service_token_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.service_token_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for service_token_id: {e}")
                });
                self
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustUpdateAuditSshSettingsBody {
            public_key:
                ::std::result::Result<super::ZeroTrustGatewayPublicKey, ::std::string::String>,
        }

        impl ::std::default::Default for ZeroTrustUpdateAuditSshSettingsBody {
            fn default() -> Self {
                Self {
                    public_key: Err("no value supplied for public_key".to_string()),
                }
            }
        }

        impl ZeroTrustUpdateAuditSshSettingsBody {
            pub fn public_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZeroTrustGatewayPublicKey>,
                T::Error: ::std::fmt::Display,
            {
                self.public_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for public_key: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustUpdateAuditSshSettingsBody>
            for super::ZeroTrustUpdateAuditSshSettingsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustUpdateAuditSshSettingsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    public_key: value.public_key?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustUpdateAuditSshSettingsBody>
            for ZeroTrustUpdateAuditSshSettingsBody
        {
            fn from(value: super::ZeroTrustUpdateAuditSshSettingsBody) -> Self {
                Self {
                    public_key: Ok(value.public_key),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZeroTrustUsersUpdateUserBody {
            email: ::std::result::Result<super::AccessSchemasEmail, ::std::string::String>,
            name: ::std::result::Result<
                super::AccessUsersComponentsSchemasName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZeroTrustUsersUpdateUserBody {
            fn default() -> Self {
                Self {
                    email: Err("no value supplied for email".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl ZeroTrustUsersUpdateUserBody {
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AccessSchemasEmail>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for email: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AccessUsersComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZeroTrustUsersUpdateUserBody> for super::ZeroTrustUsersUpdateUserBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZeroTrustUsersUpdateUserBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    email: value.email?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZeroTrustUsersUpdateUserBody> for ZeroTrustUsersUpdateUserBody {
            fn from(value: super::ZeroTrustUsersUpdateUserBody) -> Self {
                Self {
                    email: Ok(value.email),
                    name: Ok(value.name),
                }
            }
        }
