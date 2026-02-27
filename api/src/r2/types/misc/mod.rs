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
        pub struct R2AccountLevelMetrics {
            infrequent_access: ::std::result::Result<
                ::std::option::Option<super::R2ClassBasedMetrics>,
                ::std::string::String,
            >,
            standard: ::std::result::Result<
                ::std::option::Option<super::R2ClassBasedMetrics>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2AccountLevelMetrics {
            fn default() -> Self {
                Self {
                    infrequent_access: Ok(Default::default()),
                    standard: Ok(Default::default()),
                }
            }
        }

        impl R2AccountLevelMetrics {
            pub fn infrequent_access<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2ClassBasedMetrics>>,
                T::Error: ::std::fmt::Display,
            {
                self.infrequent_access = value.try_into().map_err(|e| {
                    format!("error converting supplied value for infrequent_access: {e}")
                });
                self
            }
            pub fn standard<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2ClassBasedMetrics>>,
                T::Error: ::std::fmt::Display,
            {
                self.standard = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for standard: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2AccountLevelMetrics> for super::R2AccountLevelMetrics {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2AccountLevelMetrics,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    infrequent_access: value.infrequent_access?,
                    standard: value.standard?,
                })
            }
        }

        impl ::std::convert::From<super::R2AccountLevelMetrics> for R2AccountLevelMetrics {
            fn from(value: super::R2AccountLevelMetrics) -> Self {
                Self {
                    infrequent_access: Ok(value.infrequent_access),
                    standard: Ok(value.standard),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2AddCustomDomainRequest {
            ciphers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            domain: ::std::result::Result<::std::string::String, ::std::string::String>,
            enabled: ::std::result::Result<bool, ::std::string::String>,
            min_tls: ::std::result::Result<
                ::std::option::Option<super::R2AddCustomDomainRequestMinTls>,
                ::std::string::String,
            >,
            zone_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2AddCustomDomainRequest {
            fn default() -> Self {
                Self {
                    ciphers: Ok(Default::default()),
                    domain: Err("no value supplied for domain".to_string()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    min_tls: Ok(Default::default()),
                    zone_id: Err("no value supplied for zone_id".to_string()),
                }
            }
        }

        impl R2AddCustomDomainRequest {
            pub fn ciphers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ciphers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ciphers: {e}"));
                self
            }
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn min_tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2AddCustomDomainRequestMinTls>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.min_tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for min_tls: {e}"));
                self
            }
            pub fn zone_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.zone_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zone_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2AddCustomDomainRequest> for super::R2AddCustomDomainRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2AddCustomDomainRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ciphers: value.ciphers?,
                    domain: value.domain?,
                    enabled: value.enabled?,
                    min_tls: value.min_tls?,
                    zone_id: value.zone_id?,
                })
            }
        }

        impl ::std::convert::From<super::R2AddCustomDomainRequest> for R2AddCustomDomainRequest {
            fn from(value: super::R2AddCustomDomainRequest) -> Self {
                Self {
                    ciphers: Ok(value.ciphers),
                    domain: Ok(value.domain),
                    enabled: Ok(value.enabled),
                    min_tls: Ok(value.min_tls),
                    zone_id: Ok(value.zone_id),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2AddCustomDomainRequestMinTls {
        #[serde(rename = "1.0")]
        X10,
        #[serde(rename = "1.1")]
        X11,
        #[serde(rename = "1.2")]
        X12,
        #[serde(rename = "1.3")]
        X13,
    }

    impl ::std::fmt::Display for R2AddCustomDomainRequestMinTls {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X10 => f.write_str("1.0"),
                Self::X11 => f.write_str("1.1"),
                Self::X12 => f.write_str("1.2"),
                Self::X13 => f.write_str("1.3"),
            }
        }
    }

    impl ::std::str::FromStr for R2AddCustomDomainRequestMinTls {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "1.0" => Ok(Self::X10),
                "1.1" => Ok(Self::X11),
                "1.2" => Ok(Self::X12),
                "1.3" => Ok(Self::X13),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2AddCustomDomainRequestMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2AddCustomDomainRequestMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2AddCustomDomainRequestMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2AddCustomDomainResponse {
            ciphers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            domain: ::std::result::Result<::std::string::String, ::std::string::String>,
            enabled: ::std::result::Result<bool, ::std::string::String>,
            min_tls: ::std::result::Result<
                ::std::option::Option<super::R2AddCustomDomainResponseMinTls>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2AddCustomDomainResponse {
            fn default() -> Self {
                Self {
                    ciphers: Ok(Default::default()),
                    domain: Err("no value supplied for domain".to_string()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    min_tls: Ok(Default::default()),
                }
            }
        }

        impl R2AddCustomDomainResponse {
            pub fn ciphers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ciphers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ciphers: {e}"));
                self
            }
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn min_tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2AddCustomDomainResponseMinTls>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.min_tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for min_tls: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2AddCustomDomainResponse> for super::R2AddCustomDomainResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2AddCustomDomainResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ciphers: value.ciphers?,
                    domain: value.domain?,
                    enabled: value.enabled?,
                    min_tls: value.min_tls?,
                })
            }
        }

        impl ::std::convert::From<super::R2AddCustomDomainResponse> for R2AddCustomDomainResponse {
            fn from(value: super::R2AddCustomDomainResponse) -> Self {
                Self {
                    ciphers: Ok(value.ciphers),
                    domain: Ok(value.domain),
                    enabled: Ok(value.enabled),
                    min_tls: Ok(value.min_tls),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2AddCustomDomainResponseMinTls {
        #[serde(rename = "1.0")]
        X10,
        #[serde(rename = "1.1")]
        X11,
        #[serde(rename = "1.2")]
        X12,
        #[serde(rename = "1.3")]
        X13,
    }

    impl ::std::fmt::Display for R2AddCustomDomainResponseMinTls {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X10 => f.write_str("1.0"),
                Self::X11 => f.write_str("1.1"),
                Self::X12 => f.write_str("1.2"),
                Self::X13 => f.write_str("1.3"),
            }
        }
    }

    impl ::std::str::FromStr for R2AddCustomDomainResponseMinTls {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "1.0" => Ok(Self::X10),
                "1.1" => Ok(Self::X11),
                "1.2" => Ok(Self::X12),
                "1.3" => Ok(Self::X13),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2AddCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2AddCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2AddCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2Bucket {
            creation_date: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            jurisdiction: ::std::result::Result<
                ::std::option::Option<super::R2Jurisdiction>,
                ::std::string::String,
            >,
            location: ::std::result::Result<
                ::std::option::Option<super::R2BucketLocation>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::R2BucketName>,
                ::std::string::String,
            >,
            storage_class: ::std::result::Result<
                ::std::option::Option<super::R2StorageClass>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2Bucket {
            fn default() -> Self {
                Self {
                    creation_date: Ok(Default::default()),
                    jurisdiction: Ok(Default::default()),
                    location: Ok(Default::default()),
                    name: Ok(Default::default()),
                    storage_class: Ok(Default::default()),
                }
            }
        }

        impl R2Bucket {
            pub fn creation_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.creation_date = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for creation_date: {e}"));
                self
            }
            pub fn jurisdiction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2Jurisdiction>>,
                T::Error: ::std::fmt::Display,
            {
                self.jurisdiction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for jurisdiction: {e}"));
                self
            }
            pub fn location<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2BucketLocation>>,
                T::Error: ::std::fmt::Display,
            {
                self.location = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for location: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2BucketName>>,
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

        impl ::std::convert::TryFrom<R2Bucket> for super::R2Bucket {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2Bucket,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    creation_date: value.creation_date?,
                    jurisdiction: value.jurisdiction?,
                    location: value.location?,
                    name: value.name?,
                    storage_class: value.storage_class?,
                })
            }
        }

        impl ::std::convert::From<super::R2Bucket> for R2Bucket {
            fn from(value: super::R2Bucket) -> Self {
                Self {
                    creation_date: Ok(value.creation_date),
                    jurisdiction: Ok(value.jurisdiction),
                    location: Ok(value.location),
                    name: Ok(value.name),
                    storage_class: Ok(value.storage_class),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2BucketConfig {
            bucket_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            queues: ::std::result::Result<
                ::std::vec::Vec<super::R2QueuesConfig>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2BucketConfig {
            fn default() -> Self {
                Self {
                    bucket_name: Ok(Default::default()),
                    queues: Ok(Default::default()),
                }
            }
        }

        impl R2BucketConfig {
            pub fn bucket_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket_name: {e}"));
                self
            }
            pub fn queues<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2QueuesConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.queues = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for queues: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2BucketConfig> for super::R2BucketConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2BucketConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket_name: value.bucket_name?,
                    queues: value.queues?,
                })
            }
        }

        impl ::std::convert::From<super::R2BucketConfig> for R2BucketConfig {
            fn from(value: super::R2BucketConfig) -> Self {
                Self {
                    bucket_name: Ok(value.bucket_name),
                    queues: Ok(value.queues),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2BucketLocation {
        #[serde(rename = "apac")]
        Apac,
        #[serde(rename = "eeur")]
        Eeur,
        #[serde(rename = "enam")]
        Enam,
        #[serde(rename = "weur")]
        Weur,
        #[serde(rename = "wnam")]
        Wnam,
        #[serde(rename = "oc")]
        Oc,
    }

    impl ::std::fmt::Display for R2BucketLocation {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Apac => f.write_str("apac"),
                Self::Eeur => f.write_str("eeur"),
                Self::Enam => f.write_str("enam"),
                Self::Weur => f.write_str("weur"),
                Self::Wnam => f.write_str("wnam"),
                Self::Oc => f.write_str("oc"),
            }
        }
    }

    impl ::std::str::FromStr for R2BucketLocation {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "apac" => Ok(Self::Apac),
                "eeur" => Ok(Self::Eeur),
                "enam" => Ok(Self::Enam),
                "weur" => Ok(Self::Weur),
                "wnam" => Ok(Self::Wnam),
                "oc" => Ok(Self::Oc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2BucketLocation {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2BucketLocation {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2BucketLocation {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2BucketLockRule {
            condition:
                ::std::result::Result<super::R2BucketLockRuleCondition, ::std::string::String>,
            enabled: ::std::result::Result<bool, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            prefix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2BucketLockRule {
            fn default() -> Self {
                Self {
                    condition: Err("no value supplied for condition".to_string()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    prefix: Ok(Default::default()),
                }
            }
        }

        impl R2BucketLockRule {
            pub fn condition<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2BucketLockRuleCondition>,
                T::Error: ::std::fmt::Display,
            {
                self.condition = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for condition: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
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
            pub fn prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefix: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2BucketLockRule> for super::R2BucketLockRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2BucketLockRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    condition: value.condition?,
                    enabled: value.enabled?,
                    id: value.id?,
                    prefix: value.prefix?,
                })
            }
        }

        impl ::std::convert::From<super::R2BucketLockRule> for R2BucketLockRule {
            fn from(value: super::R2BucketLockRule) -> Self {
                Self {
                    condition: Ok(value.condition),
                    enabled: Ok(value.enabled),
                    id: Ok(value.id),
                    prefix: Ok(value.prefix),
                }
            }
        }

    ///`R2BucketLockRuleCondition`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/r2_lock-rule-age-condition"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2_lock-rule-date-condition"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2_lock-rule-indefinite-condition"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum R2BucketLockRuleCondition {
        AgeCondition(R2LockRuleAgeCondition),
        DateCondition(R2LockRuleDateCondition),
        IndefiniteCondition(R2LockRuleIndefiniteCondition),
    }

    impl ::std::convert::From<R2LockRuleAgeCondition> for R2BucketLockRuleCondition {
        fn from(value: R2LockRuleAgeCondition) -> Self {
            Self::AgeCondition(value)
        }
    }

    impl ::std::convert::From<R2LockRuleDateCondition> for R2BucketLockRuleCondition {
        fn from(value: R2LockRuleDateCondition) -> Self {
            Self::DateCondition(value)
        }
    }

    impl ::std::convert::From<R2LockRuleIndefiniteCondition> for R2BucketLockRuleCondition {
        fn from(value: R2LockRuleIndefiniteCondition) -> Self {
            Self::IndefiniteCondition(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2BucketLockRuleConfig {
            rules: ::std::result::Result<
                ::std::vec::Vec<super::R2BucketLockRule>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2BucketLockRuleConfig {
            fn default() -> Self {
                Self {
                    rules: Ok(Default::default()),
                }
            }
        }

        impl R2BucketLockRuleConfig {
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2BucketLockRule>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2BucketLockRuleConfig> for super::R2BucketLockRuleConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2BucketLockRuleConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    rules: value.rules?,
                })
            }
        }

        impl ::std::convert::From<super::R2BucketLockRuleConfig> for R2BucketLockRuleConfig {
            fn from(value: super::R2BucketLockRuleConfig) -> Self {
                Self {
                    rules: Ok(value.rules),
                }
            }
        }

    ///Name of the bucket.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Name of the bucket.",
    ///  "examples": [
    ///    "example-bucket"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 3,
    ///  "pattern": "^[a-z0-9][a-z0-9-]*[a-z0-9]",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2BucketName(::std::string::String);

    impl ::std::ops::Deref for R2BucketName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2BucketName> for ::std::string::String {
        fn from(value: R2BucketName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2BucketName {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 3usize {
                return Err("shorter than 3 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9][a-z0-9-]*[a-z0-9]").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9][a-z0-9-]*[a-z0-9]\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2BucketName {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2BucketName {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2BucketName {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2BucketName {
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
        pub struct R2ClassBasedMetrics {
            published: ::std::result::Result<
                ::std::option::Option<super::R2ObjectSizeMetrics>,
                ::std::string::String,
            >,
            uploaded: ::std::result::Result<
                ::std::option::Option<super::R2ObjectSizeMetrics>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2ClassBasedMetrics {
            fn default() -> Self {
                Self {
                    published: Ok(Default::default()),
                    uploaded: Ok(Default::default()),
                }
            }
        }

        impl R2ClassBasedMetrics {
            pub fn published<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2ObjectSizeMetrics>>,
                T::Error: ::std::fmt::Display,
            {
                self.published = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for published: {e}"));
                self
            }
            pub fn uploaded<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2ObjectSizeMetrics>>,
                T::Error: ::std::fmt::Display,
            {
                self.uploaded = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for uploaded: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2ClassBasedMetrics> for super::R2ClassBasedMetrics {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ClassBasedMetrics,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    published: value.published?,
                    uploaded: value.uploaded?,
                })
            }
        }

        impl ::std::convert::From<super::R2ClassBasedMetrics> for R2ClassBasedMetrics {
            fn from(value: super::R2ClassBasedMetrics) -> Self {
                Self {
                    published: Ok(value.published),
                    uploaded: Ok(value.uploaded),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2CorsRule {
            allowed: ::std::result::Result<super::R2CorsRuleAllowed, ::std::string::String>,
            expose_headers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            max_age_seconds:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for R2CorsRule {
            fn default() -> Self {
                Self {
                    allowed: Err("no value supplied for allowed".to_string()),
                    expose_headers: Ok(Default::default()),
                    id: Ok(Default::default()),
                    max_age_seconds: Ok(Default::default()),
                }
            }
        }

        impl R2CorsRule {
            pub fn allowed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2CorsRuleAllowed>,
                T::Error: ::std::fmt::Display,
            {
                self.allowed = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allowed: {e}"));
                self
            }
            pub fn expose_headers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.expose_headers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for expose_headers: {e}")
                });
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
            pub fn max_age_seconds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.max_age_seconds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for max_age_seconds: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2CorsRule> for super::R2CorsRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2CorsRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allowed: value.allowed?,
                    expose_headers: value.expose_headers?,
                    id: value.id?,
                    max_age_seconds: value.max_age_seconds?,
                })
            }
        }

        impl ::std::convert::From<super::R2CorsRule> for R2CorsRule {
            fn from(value: super::R2CorsRule) -> Self {
                Self {
                    allowed: Ok(value.allowed),
                    expose_headers: Ok(value.expose_headers),
                    id: Ok(value.id),
                    max_age_seconds: Ok(value.max_age_seconds),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2CorsRuleAllowed {
            headers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            methods: ::std::result::Result<
                ::std::vec::Vec<super::R2CorsRuleAllowedMethodsItem>,
                ::std::string::String,
            >,
            origins: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2CorsRuleAllowed {
            fn default() -> Self {
                Self {
                    headers: Ok(Default::default()),
                    methods: Err("no value supplied for methods".to_string()),
                    origins: Err("no value supplied for origins".to_string()),
                }
            }
        }

        impl R2CorsRuleAllowed {
            pub fn headers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.headers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for headers: {e}"));
                self
            }
            pub fn methods<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2CorsRuleAllowedMethodsItem>>,
                T::Error: ::std::fmt::Display,
            {
                self.methods = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for methods: {e}"));
                self
            }
            pub fn origins<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.origins = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for origins: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2CorsRuleAllowed> for super::R2CorsRuleAllowed {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2CorsRuleAllowed,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    headers: value.headers?,
                    methods: value.methods?,
                    origins: value.origins?,
                })
            }
        }

        impl ::std::convert::From<super::R2CorsRuleAllowed> for R2CorsRuleAllowed {
            fn from(value: super::R2CorsRuleAllowed) -> Self {
                Self {
                    headers: Ok(value.headers),
                    methods: Ok(value.methods),
                    origins: Ok(value.origins),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2CorsRuleAllowedMethodsItem {
        #[serde(rename = "GET")]
        Get,
        #[serde(rename = "PUT")]
        Put,
        #[serde(rename = "POST")]
        Post,
        #[serde(rename = "DELETE")]
        Delete,
        #[serde(rename = "HEAD")]
        Head,
    }

    impl ::std::fmt::Display for R2CorsRuleAllowedMethodsItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Get => f.write_str("GET"),
                Self::Put => f.write_str("PUT"),
                Self::Post => f.write_str("POST"),
                Self::Delete => f.write_str("DELETE"),
                Self::Head => f.write_str("HEAD"),
            }
        }
    }

    impl ::std::str::FromStr for R2CorsRuleAllowedMethodsItem {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "GET" => Ok(Self::Get),
                "PUT" => Ok(Self::Put),
                "POST" => Ok(Self::Post),
                "DELETE" => Ok(Self::Delete),
                "HEAD" => Ok(Self::Head),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2CorsRuleAllowedMethodsItem {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2CorsRuleAllowedMethodsItem {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2CorsRuleAllowedMethodsItem {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2Credentials {
            access_key_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            secret_access_key: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2Credentials {
            fn default() -> Self {
                Self {
                    access_key_id: Err("no value supplied for access_key_id".to_string()),
                    secret_access_key: Err("no value supplied for secret_access_key".to_string()),
                }
            }
        }

        impl R2Credentials {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2Credentials> for super::R2Credentials {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2Credentials,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    secret_access_key: value.secret_access_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2Credentials> for R2Credentials {
            fn from(value: super::R2Credentials) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    secret_access_key: Ok(value.secret_access_key),
                }
            }
        }

    ///Use this to identify the account.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use this to identify the account.",
    ///  "examples": [
    ///    "0123456789abcdef0123456789abcdef"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[a-fA-F0-9]{32}$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2DataCatalogAccountId(::std::string::String);

    impl ::std::ops::Deref for R2DataCatalogAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogAccountId> for ::std::string::String {
        fn from(value: R2DataCatalogAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2DataCatalogAccountId {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-fA-F0-9]{32}$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-fA-F0-9]{32}$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2DataCatalogAccountId {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2DataCatalogAccountId {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2DataCatalogAccountId {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2DataCatalogAccountId {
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
        pub struct R2DataCatalogApiResponseCollection {
            errors:
                ::std::result::Result<super::R2DataCatalogApiResponseErrors, ::std::string::String>,
            messages: ::std::result::Result<
                super::R2DataCatalogApiResponseMessages,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogApiResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<
                super::R2DataCatalogApiResponseSuccess,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl R2DataCatalogApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogApiResponseErrors>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogApiResponseMessages>,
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
                    ::std::option::Option<super::R2DataCatalogApiResponseCollectionResultInfo>,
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
                T: ::std::convert::TryInto<super::R2DataCatalogApiResponseSuccess>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogApiResponseCollection>
            for super::R2DataCatalogApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogApiResponseCollection>
            for R2DataCatalogApiResponseCollection
        {
            fn from(value: super::R2DataCatalogApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogApiResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for R2DataCatalogApiResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogApiResponseCollectionResultInfo {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for page: {e}"));
                self
            }
            pub fn per_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.per_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for per_page: {e}"));
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogApiResponseCollectionResultInfo>
            for super::R2DataCatalogApiResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogApiResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogApiResponseCollectionResultInfo>
            for R2DataCatalogApiResponseCollectionResultInfo
        {
            fn from(value: super::R2DataCatalogApiResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::R2DataCatalogApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for R2DataCatalogApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::R2DataCatalogApiResponseCommonFailureErrorsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogApiResponseCommonFailure>
            for super::R2DataCatalogApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogApiResponseCommonFailure>
            for R2DataCatalogApiResponseCommonFailure
        {
            fn from(value: super::R2DataCatalogApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Ok(Default::default()),
                    message: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogApiResponseCommonFailureErrorsItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogApiResponseCommonFailureErrorsItem>
            for super::R2DataCatalogApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogApiResponseCommonFailureErrorsItem>
            for R2DataCatalogApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::R2DataCatalogApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///Contains errors if the API call was unsuccessful.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contains errors if the API call was unsuccessful.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "required": [
    ///      "code",
    ///      "message"
    ///    ],
    ///    "properties": {
    ///      "code": {
    ///        "description": "Specifies the error code.",
    ///        "type": "integer"
    ///      },
    ///      "message": {
    ///        "description": "Describes the error.",
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2DataCatalogApiResponseErrors(
        pub ::std::vec::Vec<R2DataCatalogApiResponseErrorsItem>,
    );

    impl ::std::ops::Deref for R2DataCatalogApiResponseErrors {
        type Target = ::std::vec::Vec<R2DataCatalogApiResponseErrorsItem>;
        fn deref(&self) -> &::std::vec::Vec<R2DataCatalogApiResponseErrorsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogApiResponseErrors>
        for ::std::vec::Vec<R2DataCatalogApiResponseErrorsItem>
    {
        fn from(value: R2DataCatalogApiResponseErrors) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<R2DataCatalogApiResponseErrorsItem>>
        for R2DataCatalogApiResponseErrors
    {
        fn from(value: ::std::vec::Vec<R2DataCatalogApiResponseErrorsItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogApiResponseErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2DataCatalogApiResponseErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl R2DataCatalogApiResponseErrorsItem {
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

        impl ::std::convert::TryFrom<R2DataCatalogApiResponseErrorsItem>
            for super::R2DataCatalogApiResponseErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogApiResponseErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogApiResponseErrorsItem>
            for R2DataCatalogApiResponseErrorsItem
        {
            fn from(value: super::R2DataCatalogApiResponseErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///Contains informational messages.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contains informational messages.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "required": [
    ///      "code",
    ///      "message"
    ///    ],
    ///    "properties": {
    ///      "code": {
    ///        "description": "Specifies the message code.",
    ///        "type": "integer"
    ///      },
    ///      "message": {
    ///        "description": "Contains the message text.",
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2DataCatalogApiResponseMessages(
        pub ::std::vec::Vec<R2DataCatalogApiResponseMessagesItem>,
    );

    impl ::std::ops::Deref for R2DataCatalogApiResponseMessages {
        type Target = ::std::vec::Vec<R2DataCatalogApiResponseMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<R2DataCatalogApiResponseMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogApiResponseMessages>
        for ::std::vec::Vec<R2DataCatalogApiResponseMessagesItem>
    {
        fn from(value: R2DataCatalogApiResponseMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<R2DataCatalogApiResponseMessagesItem>>
        for R2DataCatalogApiResponseMessages
    {
        fn from(value: ::std::vec::Vec<R2DataCatalogApiResponseMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogApiResponseMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2DataCatalogApiResponseMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl R2DataCatalogApiResponseMessagesItem {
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

        impl ::std::convert::TryFrom<R2DataCatalogApiResponseMessagesItem>
            for super::R2DataCatalogApiResponseMessagesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogApiResponseMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogApiResponseMessagesItem>
            for R2DataCatalogApiResponseMessagesItem
        {
            fn from(value: super::R2DataCatalogApiResponseMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogApiResponseSingle {
            errors:
                ::std::result::Result<super::R2DataCatalogApiResponseErrors, ::std::string::String>,
            messages: ::std::result::Result<
                super::R2DataCatalogApiResponseMessages,
                ::std::string::String,
            >,
            success: ::std::result::Result<
                super::R2DataCatalogApiResponseSuccess,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl R2DataCatalogApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogApiResponseErrors>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogApiResponseMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogApiResponseSuccess>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogApiResponseSingle>
            for super::R2DataCatalogApiResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogApiResponseSingle>
            for R2DataCatalogApiResponseSingle
        {
            fn from(value: super::R2DataCatalogApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

    ///Indicates whether the API call was successful.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicates whether the API call was successful.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2DataCatalogApiResponseSuccess(pub bool);

    impl ::std::ops::Deref for R2DataCatalogApiResponseSuccess {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogApiResponseSuccess> for bool {
        fn from(value: R2DataCatalogApiResponseSuccess) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for R2DataCatalogApiResponseSuccess {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for R2DataCatalogApiResponseSuccess {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2DataCatalogApiResponseSuccess {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for R2DataCatalogApiResponseSuccess {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for R2DataCatalogApiResponseSuccess {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Specifies the R2 bucket name.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the R2 bucket name.",
    ///  "examples": [
    ///    "my-data-bucket"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 63,
    ///  "minLength": 3,
    ///  "pattern": "^[a-z0-9]([a-z0-9\\-]*[a-z0-9])?$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2DataCatalogBucketName(::std::string::String);

    impl ::std::ops::Deref for R2DataCatalogBucketName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogBucketName> for ::std::string::String {
        fn from(value: R2DataCatalogBucketName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2DataCatalogBucketName {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            if value.chars().count() > 63usize {
                return Err("longer than 63 characters".into());
            }
            if value.chars().count() < 3usize {
                return Err("shorter than 3 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9]([a-z0-9\\-]*[a-z0-9])?$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9]([a-z0-9\\-]*[a-z0-9])?$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2DataCatalogBucketName {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2DataCatalogBucketName {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2DataCatalogBucketName {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2DataCatalogBucketName {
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
        pub struct R2DataCatalogCatalog {
            bucket: ::std::result::Result<::std::string::String, ::std::string::String>,
            credential_status: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogCredentialStatus>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::uuid::Uuid, ::std::string::String>,
            maintenance_config: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogCatalogMaintenanceConfig>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            status: ::std::result::Result<super::R2DataCatalogCatalogStatus, ::std::string::String>,
        }

        impl ::std::default::Default for R2DataCatalogCatalog {
            fn default() -> Self {
                Self {
                    bucket: Err("no value supplied for bucket".to_string()),
                    credential_status: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    maintenance_config: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    status: Err("no value supplied for status".to_string()),
                }
            }
        }

        impl R2DataCatalogCatalog {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn credential_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogCredentialStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.credential_status = value.try_into().map_err(|e| {
                    format!("error converting supplied value for credential_status: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::uuid::Uuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn maintenance_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogCatalogMaintenanceConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.maintenance_config = value.try_into().map_err(|e| {
                    format!("error converting supplied value for maintenance_config: {e}")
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
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCatalogStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogCatalog> for super::R2DataCatalogCatalog {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCatalog,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    credential_status: value.credential_status?,
                    id: value.id?,
                    maintenance_config: value.maintenance_config?,
                    name: value.name?,
                    status: value.status?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCatalog> for R2DataCatalogCatalog {
            fn from(value: super::R2DataCatalogCatalog) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    credential_status: Ok(value.credential_status),
                    id: Ok(value.id),
                    maintenance_config: Ok(value.maintenance_config),
                    name: Ok(value.name),
                    status: Ok(value.status),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogCatalogActivationResponse {
            id: ::std::result::Result<::uuid::Uuid, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2DataCatalogCatalogActivationResponse {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl R2DataCatalogCatalogActivationResponse {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::uuid::Uuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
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
        }

        impl ::std::convert::TryFrom<R2DataCatalogCatalogActivationResponse>
            for super::R2DataCatalogCatalogActivationResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCatalogActivationResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCatalogActivationResponse>
            for R2DataCatalogCatalogActivationResponse
        {
            fn from(value: super::R2DataCatalogCatalogActivationResponse) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogCatalogCompactionConfig {
            state: ::std::result::Result<
                super::R2DataCatalogCatalogMaintenanceState,
                ::std::string::String,
            >,
            target_size_mb: ::std::result::Result<
                super::R2DataCatalogCatalogTargetFileSize,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogCatalogCompactionConfig {
            fn default() -> Self {
                Self {
                    state: Err("no value supplied for state".to_string()),
                    target_size_mb: Err("no value supplied for target_size_mb".to_string()),
                }
            }
        }

        impl R2DataCatalogCatalogCompactionConfig {
            pub fn state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCatalogMaintenanceState>,
                T::Error: ::std::fmt::Display,
            {
                self.state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for state: {e}"));
                self
            }
            pub fn target_size_mb<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCatalogTargetFileSize>,
                T::Error: ::std::fmt::Display,
            {
                self.target_size_mb = value.try_into().map_err(|e| {
                    format!("error converting supplied value for target_size_mb: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogCatalogCompactionConfig>
            for super::R2DataCatalogCatalogCompactionConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCatalogCompactionConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    state: value.state?,
                    target_size_mb: value.target_size_mb?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCatalogCompactionConfig>
            for R2DataCatalogCatalogCompactionConfig
        {
            fn from(value: super::R2DataCatalogCatalogCompactionConfig) -> Self {
                Self {
                    state: Ok(value.state),
                    target_size_mb: Ok(value.target_size_mb),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogCatalogCredentialRequest {
            token: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2DataCatalogCatalogCredentialRequest {
            fn default() -> Self {
                Self {
                    token: Err("no value supplied for token".to_string()),
                }
            }
        }

        impl R2DataCatalogCatalogCredentialRequest {
            pub fn token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.token = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for token: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogCatalogCredentialRequest>
            for super::R2DataCatalogCatalogCredentialRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCatalogCredentialRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    token: value.token?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCatalogCredentialRequest>
            for R2DataCatalogCatalogCredentialRequest
        {
            fn from(value: super::R2DataCatalogCatalogCredentialRequest) -> Self {
                Self {
                    token: Ok(value.token),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogCatalogList {
            warehouses: ::std::result::Result<
                ::std::vec::Vec<super::R2DataCatalogCatalog>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogCatalogList {
            fn default() -> Self {
                Self {
                    warehouses: Err("no value supplied for warehouses".to_string()),
                }
            }
        }

        impl R2DataCatalogCatalogList {
            pub fn warehouses<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2DataCatalogCatalog>>,
                T::Error: ::std::fmt::Display,
            {
                self.warehouses = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for warehouses: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogCatalogList> for super::R2DataCatalogCatalogList {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCatalogList,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    warehouses: value.warehouses?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCatalogList> for R2DataCatalogCatalogList {
            fn from(value: super::R2DataCatalogCatalogList) -> Self {
                Self {
                    warehouses: Ok(value.warehouses),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogCatalogMaintenanceConfig {
            compaction: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogCatalogCompactionConfig>,
                ::std::string::String,
            >,
            snapshot_expiration: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogSnapshotExpirationConfig>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogCatalogMaintenanceConfig {
            fn default() -> Self {
                Self {
                    compaction: Ok(Default::default()),
                    snapshot_expiration: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogCatalogMaintenanceConfig {
            pub fn compaction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogCatalogCompactionConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.compaction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for compaction: {e}"));
                self
            }
            pub fn snapshot_expiration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogSnapshotExpirationConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.snapshot_expiration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snapshot_expiration: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogCatalogMaintenanceConfig>
            for super::R2DataCatalogCatalogMaintenanceConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCatalogMaintenanceConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    compaction: value.compaction?,
                    snapshot_expiration: value.snapshot_expiration?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCatalogMaintenanceConfig>
            for R2DataCatalogCatalogMaintenanceConfig
        {
            fn from(value: super::R2DataCatalogCatalogMaintenanceConfig) -> Self {
                Self {
                    compaction: Ok(value.compaction),
                    snapshot_expiration: Ok(value.snapshot_expiration),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogCatalogMaintenanceConfigResponse {
            credential_status:
                ::std::result::Result<super::R2DataCatalogCredentialStatus, ::std::string::String>,
            maintenance_config: ::std::result::Result<
                super::R2DataCatalogCatalogMaintenanceConfig,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogCatalogMaintenanceConfigResponse {
            fn default() -> Self {
                Self {
                    credential_status: Err("no value supplied for credential_status".to_string()),
                    maintenance_config: Err("no value supplied for maintenance_config".to_string()),
                }
            }
        }

        impl R2DataCatalogCatalogMaintenanceConfigResponse {
            pub fn credential_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCredentialStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.credential_status = value.try_into().map_err(|e| {
                    format!("error converting supplied value for credential_status: {e}")
                });
                self
            }
            pub fn maintenance_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCatalogMaintenanceConfig>,
                T::Error: ::std::fmt::Display,
            {
                self.maintenance_config = value.try_into().map_err(|e| {
                    format!("error converting supplied value for maintenance_config: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogCatalogMaintenanceConfigResponse>
            for super::R2DataCatalogCatalogMaintenanceConfigResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCatalogMaintenanceConfigResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    credential_status: value.credential_status?,
                    maintenance_config: value.maintenance_config?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCatalogMaintenanceConfigResponse>
            for R2DataCatalogCatalogMaintenanceConfigResponse
        {
            fn from(value: super::R2DataCatalogCatalogMaintenanceConfigResponse) -> Self {
                Self {
                    credential_status: Ok(value.credential_status),
                    maintenance_config: Ok(value.maintenance_config),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2DataCatalogCatalogMaintenanceState {
        #[serde(rename = "enabled")]
        Enabled,
        #[serde(rename = "disabled")]
        Disabled,
    }

    impl ::std::fmt::Display for R2DataCatalogCatalogMaintenanceState {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Enabled => f.write_str("enabled"),
                Self::Disabled => f.write_str("disabled"),
            }
        }
    }

    impl ::std::str::FromStr for R2DataCatalogCatalogMaintenanceState {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "enabled" => Ok(Self::Enabled),
                "disabled" => Ok(Self::Disabled),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2DataCatalogCatalogMaintenanceState {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2DataCatalogCatalogMaintenanceState {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2DataCatalogCatalogMaintenanceState {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Contains request to update catalog maintenance configuration.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contains request to update catalog maintenance
    /// configuration.",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/r2-data-catalog_maintenance-update-params"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2DataCatalogCatalogMaintenanceUpdateRequest(
        pub R2DataCatalogMaintenanceUpdateParams,
    );

    impl ::std::ops::Deref for R2DataCatalogCatalogMaintenanceUpdateRequest {
        type Target = R2DataCatalogMaintenanceUpdateParams;
        fn deref(&self) -> &R2DataCatalogMaintenanceUpdateParams {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogCatalogMaintenanceUpdateRequest>
        for R2DataCatalogMaintenanceUpdateParams
    {
        fn from(value: R2DataCatalogCatalogMaintenanceUpdateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<R2DataCatalogMaintenanceUpdateParams>
        for R2DataCatalogCatalogMaintenanceUpdateRequest
    {
        fn from(value: R2DataCatalogMaintenanceUpdateParams) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogCompactionUpdateParams {
            state: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogCatalogMaintenanceState>,
                ::std::string::String,
            >,
            target_size_mb: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogCatalogTargetFileSize>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogCompactionUpdateParams {
            fn default() -> Self {
                Self {
                    state: Ok(Default::default()),
                    target_size_mb: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogCompactionUpdateParams {
            pub fn state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogCatalogMaintenanceState>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for state: {e}"));
                self
            }
            pub fn target_size_mb<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogCatalogTargetFileSize>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.target_size_mb = value.try_into().map_err(|e| {
                    format!("error converting supplied value for target_size_mb: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogCompactionUpdateParams>
            for super::R2DataCatalogCompactionUpdateParams
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogCompactionUpdateParams,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    state: value.state?,
                    target_size_mb: value.target_size_mb?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogCompactionUpdateParams>
            for R2DataCatalogCompactionUpdateParams
        {
            fn from(value: super::R2DataCatalogCompactionUpdateParams) -> Self {
                Self {
                    state: Ok(value.state),
                    target_size_mb: Ok(value.target_size_mb),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2DataCatalogCredentialStatus {
        #[serde(rename = "present")]
        Present,
        #[serde(rename = "absent")]
        Absent,
    }

    impl ::std::fmt::Display for R2DataCatalogCredentialStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Present => f.write_str("present"),
                Self::Absent => f.write_str("absent"),
            }
        }
    }

    impl ::std::str::FromStr for R2DataCatalogCredentialStatus {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "present" => Ok(Self::Present),
                "absent" => Ok(Self::Absent),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2DataCatalogCredentialStatus {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2DataCatalogCredentialStatus {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2DataCatalogCredentialStatus {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogMaintenanceUpdateParams {
            compaction: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogCompactionUpdateParams>,
                ::std::string::String,
            >,
            snapshot_expiration: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogSnapshotExpirationUpdateParams>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogMaintenanceUpdateParams {
            fn default() -> Self {
                Self {
                    compaction: Ok(Default::default()),
                    snapshot_expiration: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogMaintenanceUpdateParams {
            pub fn compaction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogCompactionUpdateParams>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.compaction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for compaction: {e}"));
                self
            }
            pub fn snapshot_expiration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogSnapshotExpirationUpdateParams>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.snapshot_expiration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snapshot_expiration: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogMaintenanceUpdateParams>
            for super::R2DataCatalogMaintenanceUpdateParams
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogMaintenanceUpdateParams,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    compaction: value.compaction?,
                    snapshot_expiration: value.snapshot_expiration?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogMaintenanceUpdateParams>
            for R2DataCatalogMaintenanceUpdateParams
        {
            fn from(value: super::R2DataCatalogMaintenanceUpdateParams) -> Self {
                Self {
                    compaction: Ok(value.compaction),
                    snapshot_expiration: Ok(value.snapshot_expiration),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogNamespaceDetails {
            created_at: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            namespace: ::std::result::Result<
                super::R2DataCatalogNamespaceIdentifier,
                ::std::string::String,
            >,
            namespace_uuid: ::std::result::Result<::uuid::Uuid, ::std::string::String>,
            updated_at: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogNamespaceDetails {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    namespace: Err("no value supplied for namespace".to_string()),
                    namespace_uuid: Err("no value supplied for namespace_uuid".to_string()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogNamespaceDetails {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn namespace<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogNamespaceIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace: {e}"));
                self
            }
            pub fn namespace_uuid<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::uuid::Uuid>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace_uuid = value.try_into().map_err(|e| {
                    format!("error converting supplied value for namespace_uuid: {e}")
                });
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

        impl ::std::convert::TryFrom<R2DataCatalogNamespaceDetails>
            for super::R2DataCatalogNamespaceDetails
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogNamespaceDetails,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    namespace: value.namespace?,
                    namespace_uuid: value.namespace_uuid?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogNamespaceDetails> for R2DataCatalogNamespaceDetails {
            fn from(value: super::R2DataCatalogNamespaceDetails) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    namespace: Ok(value.namespace),
                    namespace_uuid: Ok(value.namespace_uuid),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

    ///Specifies the hierarchical namespace parts as an array of strings.
    ///For example, ["bronze", "analytics"] represents the namespace
    /// "bronze.analytics".
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the hierarchical namespace parts as an array
    /// of strings.\nFor example, [\"bronze\", \"analytics\"] represents the
    /// namespace \"bronze.analytics\".\n",
    ///  "examples": [
    ///    [
    ///      "bronze",
    ///      "analytics"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string"
    ///  },
    ///  "maxItems": 16,
    ///  "minItems": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2DataCatalogNamespaceIdentifier(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for R2DataCatalogNamespaceIdentifier {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogNamespaceIdentifier>
        for ::std::vec::Vec<::std::string::String>
    {
        fn from(value: R2DataCatalogNamespaceIdentifier) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogNamespaceListResponse {
            details: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<super::R2DataCatalogNamespaceDetails>>,
                ::std::string::String,
            >,
            namespace_uuids: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::uuid::Uuid>>,
                ::std::string::String,
            >,
            namespaces: ::std::result::Result<
                ::std::vec::Vec<super::R2DataCatalogNamespaceIdentifier>,
                ::std::string::String,
            >,
            next_page_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogNamespaceListResponse {
            fn default() -> Self {
                Self {
                    details: Ok(Default::default()),
                    namespace_uuids: Ok(Default::default()),
                    namespaces: Err("no value supplied for namespaces".to_string()),
                    next_page_token: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogNamespaceListResponse {
            pub fn details<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<super::R2DataCatalogNamespaceDetails>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.details = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for details: {e}"));
                self
            }
            pub fn namespace_uuids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::vec::Vec<::uuid::Uuid>>>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace_uuids = value.try_into().map_err(|e| {
                    format!("error converting supplied value for namespace_uuids: {e}")
                });
                self
            }
            pub fn namespaces<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::R2DataCatalogNamespaceIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.namespaces = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespaces: {e}"));
                self
            }
            pub fn next_page_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.next_page_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for next_page_token: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogNamespaceListResponse>
            for super::R2DataCatalogNamespaceListResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogNamespaceListResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    details: value.details?,
                    namespace_uuids: value.namespace_uuids?,
                    namespaces: value.namespaces?,
                    next_page_token: value.next_page_token?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogNamespaceListResponse>
            for R2DataCatalogNamespaceListResponse
        {
            fn from(value: super::R2DataCatalogNamespaceListResponse) -> Self {
                Self {
                    details: Ok(value.details),
                    namespace_uuids: Ok(value.namespace_uuids),
                    namespaces: Ok(value.namespaces),
                    next_page_token: Ok(value.next_page_token),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogSnapshotExpirationConfig {
            max_snapshot_age: ::std::result::Result<
                super::R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge,
                ::std::string::String,
            >,
            min_snapshots_to_keep:
                ::std::result::Result<::std::num::NonZeroU64, ::std::string::String>,
            state: ::std::result::Result<
                super::R2DataCatalogCatalogMaintenanceState,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogSnapshotExpirationConfig {
            fn default() -> Self {
                Self {
                    max_snapshot_age: Err("no value supplied for max_snapshot_age".to_string()),
                    min_snapshots_to_keep: Err(
                        "no value supplied for min_snapshots_to_keep".to_string()
                    ),
                    state: Err("no value supplied for state".to_string()),
                }
            }
        }

        impl R2DataCatalogSnapshotExpirationConfig {
            pub fn max_snapshot_age<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.max_snapshot_age = value.try_into().map_err(|e| {
                    format!("error converting supplied value for max_snapshot_age: {e}")
                });
                self
            }
            pub fn min_snapshots_to_keep<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::num::NonZeroU64>,
                T::Error: ::std::fmt::Display,
            {
                self.min_snapshots_to_keep = value.try_into().map_err(|e| {
                    format!("error converting supplied value for min_snapshots_to_keep: {e}")
                });
                self
            }
            pub fn state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCatalogMaintenanceState>,
                T::Error: ::std::fmt::Display,
            {
                self.state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for state: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogSnapshotExpirationConfig>
            for super::R2DataCatalogSnapshotExpirationConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogSnapshotExpirationConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    max_snapshot_age: value.max_snapshot_age?,
                    min_snapshots_to_keep: value.min_snapshots_to_keep?,
                    state: value.state?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogSnapshotExpirationConfig>
            for R2DataCatalogSnapshotExpirationConfig
        {
            fn from(value: super::R2DataCatalogSnapshotExpirationConfig) -> Self {
                Self {
                    max_snapshot_age: Ok(value.max_snapshot_age),
                    min_snapshots_to_keep: Ok(value.min_snapshots_to_keep),
                    state: Ok(value.state),
                }
            }
        }

    ///Specifies the maximum age for snapshots. The system deletes snapshots
    /// older than this age. Format: <number><unit> where unit is d (days),
    /// h (hours), m (minutes), or s (seconds). Examples: "7d" (7 days),
    /// "48h" (48 hours), "2880m" (2,880 minutes). Defaults to "7d".
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the maximum age for snapshots. The system
    /// deletes snapshots older than this age.\nFormat: <number><unit> where
    /// unit is d (days), h (hours), m (minutes), or s (seconds).\nExamples:
    /// \"7d\" (7 days), \"48h\" (48 hours), \"2880m\" (2,880
    /// minutes).\nDefaults to \"7d\".\n",
    ///  "examples": [
    ///    "7d"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^\\d+(d|h|m|s)$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge(::std::string::String);

    impl ::std::ops::Deref for R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge>
        for ::std::string::String
    {
        fn from(value: R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^\\d+(d|h|m|s)$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^\\d+(d|h|m|s)$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2DataCatalogSnapshotExpirationConfigMaxSnapshotAge {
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
        pub struct R2DataCatalogSnapshotExpirationUpdateParams {
            max_snapshot_age: ::std::result::Result<
                ::std::option::Option<
                    super::R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge,
                >,
                ::std::string::String,
            >,
            min_snapshots_to_keep: ::std::result::Result<
                ::std::option::Option<::std::num::NonZeroU64>,
                ::std::string::String,
            >,
            state: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogCatalogMaintenanceState>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogSnapshotExpirationUpdateParams {
            fn default() -> Self {
                Self {
                    max_snapshot_age: Ok(Default::default()),
                    min_snapshots_to_keep: Ok(Default::default()),
                    state: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogSnapshotExpirationUpdateParams {
            pub fn max_snapshot_age<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.max_snapshot_age = value.try_into().map_err(|e| {
                    format!("error converting supplied value for max_snapshot_age: {e}")
                });
                self
            }
            pub fn min_snapshots_to_keep<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::num::NonZeroU64>>,
                T::Error: ::std::fmt::Display,
            {
                self.min_snapshots_to_keep = value.try_into().map_err(|e| {
                    format!("error converting supplied value for min_snapshots_to_keep: {e}")
                });
                self
            }
            pub fn state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogCatalogMaintenanceState>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for state: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogSnapshotExpirationUpdateParams>
            for super::R2DataCatalogSnapshotExpirationUpdateParams
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogSnapshotExpirationUpdateParams,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    max_snapshot_age: value.max_snapshot_age?,
                    min_snapshots_to_keep: value.min_snapshots_to_keep?,
                    state: value.state?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogSnapshotExpirationUpdateParams>
            for R2DataCatalogSnapshotExpirationUpdateParams
        {
            fn from(value: super::R2DataCatalogSnapshotExpirationUpdateParams) -> Self {
                Self {
                    max_snapshot_age: Ok(value.max_snapshot_age),
                    min_snapshots_to_keep: Ok(value.min_snapshots_to_keep),
                    state: Ok(value.state),
                }
            }
        }

    ///Updates the maximum age for snapshots optionally.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Updates the maximum age for snapshots optionally.",
    ///  "type": "string",
    ///  "pattern": "^\\d+(d|h|m|s)$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge(::std::string::String);

    impl ::std::ops::Deref for R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge>
        for ::std::string::String
    {
        fn from(value: R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^\\d+(d|h|m|s)$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^\\d+(d|h|m|s)$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2DataCatalogSnapshotExpirationUpdateParamsMaxSnapshotAge {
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
        pub struct R2DataCatalogTableCompactionConfig {
            state: ::std::result::Result<
                super::R2DataCatalogCatalogMaintenanceState,
                ::std::string::String,
            >,
            target_size_mb: ::std::result::Result<
                super::R2DataCatalogCatalogTargetFileSize,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogTableCompactionConfig {
            fn default() -> Self {
                Self {
                    state: Err("no value supplied for state".to_string()),
                    target_size_mb: Err("no value supplied for target_size_mb".to_string()),
                }
            }
        }

        impl R2DataCatalogTableCompactionConfig {
            pub fn state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCatalogMaintenanceState>,
                T::Error: ::std::fmt::Display,
            {
                self.state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for state: {e}"));
                self
            }
            pub fn target_size_mb<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogCatalogTargetFileSize>,
                T::Error: ::std::fmt::Display,
            {
                self.target_size_mb = value.try_into().map_err(|e| {
                    format!("error converting supplied value for target_size_mb: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogTableCompactionConfig>
            for super::R2DataCatalogTableCompactionConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogTableCompactionConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    state: value.state?,
                    target_size_mb: value.target_size_mb?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogTableCompactionConfig>
            for R2DataCatalogTableCompactionConfig
        {
            fn from(value: super::R2DataCatalogTableCompactionConfig) -> Self {
                Self {
                    state: Ok(value.state),
                    target_size_mb: Ok(value.target_size_mb),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogTableDetails {
            created_at: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            identifier:
                ::std::result::Result<super::R2DataCatalogTableIdentifier, ::std::string::String>,
            location: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            metadata_location: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            table_uuid: ::std::result::Result<::uuid::Uuid, ::std::string::String>,
            updated_at: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogTableDetails {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    identifier: Err("no value supplied for identifier".to_string()),
                    location: Ok(Default::default()),
                    metadata_location: Ok(Default::default()),
                    table_uuid: Err("no value supplied for table_uuid".to_string()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogTableDetails {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn identifier<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogTableIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.identifier = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for identifier: {e}"));
                self
            }
            pub fn location<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.location = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for location: {e}"));
                self
            }
            pub fn metadata_location<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata_location = value.try_into().map_err(|e| {
                    format!("error converting supplied value for metadata_location: {e}")
                });
                self
            }
            pub fn table_uuid<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::uuid::Uuid>,
                T::Error: ::std::fmt::Display,
            {
                self.table_uuid = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for table_uuid: {e}"));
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

        impl ::std::convert::TryFrom<R2DataCatalogTableDetails> for super::R2DataCatalogTableDetails {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogTableDetails,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    identifier: value.identifier?,
                    location: value.location?,
                    metadata_location: value.metadata_location?,
                    table_uuid: value.table_uuid?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogTableDetails> for R2DataCatalogTableDetails {
            fn from(value: super::R2DataCatalogTableDetails) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    identifier: Ok(value.identifier),
                    location: Ok(value.location),
                    metadata_location: Ok(value.metadata_location),
                    table_uuid: Ok(value.table_uuid),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogTableIdentifier {
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            namespace: ::std::result::Result<
                super::R2DataCatalogNamespaceIdentifier,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogTableIdentifier {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                    namespace: Err("no value supplied for namespace".to_string()),
                }
            }
        }

        impl R2DataCatalogTableIdentifier {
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
            pub fn namespace<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogNamespaceIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogTableIdentifier> for super::R2DataCatalogTableIdentifier {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogTableIdentifier,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    namespace: value.namespace?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogTableIdentifier> for R2DataCatalogTableIdentifier {
            fn from(value: super::R2DataCatalogTableIdentifier) -> Self {
                Self {
                    name: Ok(value.name),
                    namespace: Ok(value.namespace),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogTableListResponse {
            details: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<super::R2DataCatalogTableDetails>>,
                ::std::string::String,
            >,
            identifiers: ::std::result::Result<
                ::std::vec::Vec<super::R2DataCatalogTableIdentifier>,
                ::std::string::String,
            >,
            next_page_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            table_uuids: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::uuid::Uuid>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogTableListResponse {
            fn default() -> Self {
                Self {
                    details: Ok(Default::default()),
                    identifiers: Err("no value supplied for identifiers".to_string()),
                    next_page_token: Ok(Default::default()),
                    table_uuids: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogTableListResponse {
            pub fn details<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<super::R2DataCatalogTableDetails>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.details = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for details: {e}"));
                self
            }
            pub fn identifiers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2DataCatalogTableIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.identifiers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for identifiers: {e}"));
                self
            }
            pub fn next_page_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.next_page_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for next_page_token: {e}")
                });
                self
            }
            pub fn table_uuids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::vec::Vec<::uuid::Uuid>>>,
                T::Error: ::std::fmt::Display,
            {
                self.table_uuids = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for table_uuids: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogTableListResponse>
            for super::R2DataCatalogTableListResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogTableListResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    details: value.details?,
                    identifiers: value.identifiers?,
                    next_page_token: value.next_page_token?,
                    table_uuids: value.table_uuids?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogTableListResponse>
            for R2DataCatalogTableListResponse
        {
            fn from(value: super::R2DataCatalogTableListResponse) -> Self {
                Self {
                    details: Ok(value.details),
                    identifiers: Ok(value.identifiers),
                    next_page_token: Ok(value.next_page_token),
                    table_uuids: Ok(value.table_uuids),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogTableMaintenanceConfig {
            compaction: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogTableCompactionConfig>,
                ::std::string::String,
            >,
            snapshot_expiration: ::std::result::Result<
                ::std::option::Option<super::R2DataCatalogSnapshotExpirationConfig>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogTableMaintenanceConfig {
            fn default() -> Self {
                Self {
                    compaction: Ok(Default::default()),
                    snapshot_expiration: Ok(Default::default()),
                }
            }
        }

        impl R2DataCatalogTableMaintenanceConfig {
            pub fn compaction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogTableCompactionConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.compaction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for compaction: {e}"));
                self
            }
            pub fn snapshot_expiration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2DataCatalogSnapshotExpirationConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.snapshot_expiration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snapshot_expiration: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogTableMaintenanceConfig>
            for super::R2DataCatalogTableMaintenanceConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogTableMaintenanceConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    compaction: value.compaction?,
                    snapshot_expiration: value.snapshot_expiration?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogTableMaintenanceConfig>
            for R2DataCatalogTableMaintenanceConfig
        {
            fn from(value: super::R2DataCatalogTableMaintenanceConfig) -> Self {
                Self {
                    compaction: Ok(value.compaction),
                    snapshot_expiration: Ok(value.snapshot_expiration),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2DataCatalogTableMaintenanceConfigResponse {
            maintenance_config: ::std::result::Result<
                super::R2DataCatalogTableMaintenanceConfig,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2DataCatalogTableMaintenanceConfigResponse {
            fn default() -> Self {
                Self {
                    maintenance_config: Err("no value supplied for maintenance_config".to_string()),
                }
            }
        }

        impl R2DataCatalogTableMaintenanceConfigResponse {
            pub fn maintenance_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2DataCatalogTableMaintenanceConfig>,
                T::Error: ::std::fmt::Display,
            {
                self.maintenance_config = value.try_into().map_err(|e| {
                    format!("error converting supplied value for maintenance_config: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2DataCatalogTableMaintenanceConfigResponse>
            for super::R2DataCatalogTableMaintenanceConfigResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2DataCatalogTableMaintenanceConfigResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    maintenance_config: value.maintenance_config?,
                })
            }
        }

        impl ::std::convert::From<super::R2DataCatalogTableMaintenanceConfigResponse>
            for R2DataCatalogTableMaintenanceConfigResponse
        {
            fn from(value: super::R2DataCatalogTableMaintenanceConfigResponse) -> Self {
                Self {
                    maintenance_config: Ok(value.maintenance_config),
                }
            }
        }

    ///Contains request to update table maintenance configuration.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contains request to update table maintenance
    /// configuration.",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/r2-data-catalog_maintenance-update-params"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2DataCatalogTableMaintenanceUpdateRequest(pub R2DataCatalogMaintenanceUpdateParams);

    impl ::std::ops::Deref for R2DataCatalogTableMaintenanceUpdateRequest {
        type Target = R2DataCatalogMaintenanceUpdateParams;
        fn deref(&self) -> &R2DataCatalogMaintenanceUpdateParams {
            &self.0
        }
    }

    impl ::std::convert::From<R2DataCatalogTableMaintenanceUpdateRequest>
        for R2DataCatalogMaintenanceUpdateParams
    {
        fn from(value: R2DataCatalogTableMaintenanceUpdateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<R2DataCatalogMaintenanceUpdateParams>
        for R2DataCatalogTableMaintenanceUpdateRequest
    {
        fn from(value: R2DataCatalogMaintenanceUpdateParams) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EditCustomDomainRequest {
            ciphers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            min_tls: ::std::result::Result<
                ::std::option::Option<super::R2EditCustomDomainRequestMinTls>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EditCustomDomainRequest {
            fn default() -> Self {
                Self {
                    ciphers: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    min_tls: Ok(Default::default()),
                }
            }
        }

        impl R2EditCustomDomainRequest {
            pub fn ciphers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ciphers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ciphers: {e}"));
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
            pub fn min_tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EditCustomDomainRequestMinTls>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.min_tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for min_tls: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EditCustomDomainRequest> for super::R2EditCustomDomainRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EditCustomDomainRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ciphers: value.ciphers?,
                    enabled: value.enabled?,
                    min_tls: value.min_tls?,
                })
            }
        }

        impl ::std::convert::From<super::R2EditCustomDomainRequest> for R2EditCustomDomainRequest {
            fn from(value: super::R2EditCustomDomainRequest) -> Self {
                Self {
                    ciphers: Ok(value.ciphers),
                    enabled: Ok(value.enabled),
                    min_tls: Ok(value.min_tls),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EditCustomDomainRequestMinTls {
        #[serde(rename = "1.0")]
        X10,
        #[serde(rename = "1.1")]
        X11,
        #[serde(rename = "1.2")]
        X12,
        #[serde(rename = "1.3")]
        X13,
    }

    impl ::std::fmt::Display for R2EditCustomDomainRequestMinTls {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X10 => f.write_str("1.0"),
                Self::X11 => f.write_str("1.1"),
                Self::X12 => f.write_str("1.2"),
                Self::X13 => f.write_str("1.3"),
            }
        }
    }

    impl ::std::str::FromStr for R2EditCustomDomainRequestMinTls {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "1.0" => Ok(Self::X10),
                "1.1" => Ok(Self::X11),
                "1.2" => Ok(Self::X12),
                "1.3" => Ok(Self::X13),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EditCustomDomainRequestMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EditCustomDomainRequestMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EditCustomDomainRequestMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EditCustomDomainResponse {
            ciphers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            domain: ::std::result::Result<::std::string::String, ::std::string::String>,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            min_tls: ::std::result::Result<
                ::std::option::Option<super::R2EditCustomDomainResponseMinTls>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EditCustomDomainResponse {
            fn default() -> Self {
                Self {
                    ciphers: Ok(Default::default()),
                    domain: Err("no value supplied for domain".to_string()),
                    enabled: Ok(Default::default()),
                    min_tls: Ok(Default::default()),
                }
            }
        }

        impl R2EditCustomDomainResponse {
            pub fn ciphers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ciphers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ciphers: {e}"));
                self
            }
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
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
            pub fn min_tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EditCustomDomainResponseMinTls>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.min_tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for min_tls: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EditCustomDomainResponse> for super::R2EditCustomDomainResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EditCustomDomainResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ciphers: value.ciphers?,
                    domain: value.domain?,
                    enabled: value.enabled?,
                    min_tls: value.min_tls?,
                })
            }
        }

        impl ::std::convert::From<super::R2EditCustomDomainResponse> for R2EditCustomDomainResponse {
            fn from(value: super::R2EditCustomDomainResponse) -> Self {
                Self {
                    ciphers: Ok(value.ciphers),
                    domain: Ok(value.domain),
                    enabled: Ok(value.enabled),
                    min_tls: Ok(value.min_tls),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EditCustomDomainResponseMinTls {
        #[serde(rename = "1.0")]
        X10,
        #[serde(rename = "1.1")]
        X11,
        #[serde(rename = "1.2")]
        X12,
        #[serde(rename = "1.3")]
        X13,
    }

    impl ::std::fmt::Display for R2EditCustomDomainResponseMinTls {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X10 => f.write_str("1.0"),
                Self::X11 => f.write_str("1.1"),
                Self::X12 => f.write_str("1.2"),
                Self::X13 => f.write_str("1.3"),
            }
        }
    }

    impl ::std::str::FromStr for R2EditCustomDomainResponseMinTls {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "1.0" => Ok(Self::X10),
                "1.1" => Ok(Self::X11),
                "1.2" => Ok(Self::X12),
                "1.3" => Ok(Self::X13),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EditCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EditCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EditCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EditManagedDomainRequest {
            enabled: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for R2EditManagedDomainRequest {
            fn default() -> Self {
                Self {
                    enabled: Err("no value supplied for enabled".to_string()),
                }
            }
        }

        impl R2EditManagedDomainRequest {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EditManagedDomainRequest> for super::R2EditManagedDomainRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EditManagedDomainRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::R2EditManagedDomainRequest> for R2EditManagedDomainRequest {
            fn from(value: super::R2EditManagedDomainRequest) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyAws {
            destination: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyAwsDestination>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyAwsSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyAws {
            fn default() -> Self {
                Self {
                    destination: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyAws {
            pub fn destination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyAwsDestination>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.destination = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destination: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2EnableSippyAwsSource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyAws> for super::R2EnableSippyAws {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyAws,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    destination: value.destination?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyAws> for R2EnableSippyAws {
            fn from(value: super::R2EnableSippyAws) -> Self {
                Self {
                    destination: Ok(value.destination),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyAwsDestination {
            access_key_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyAwsDestinationProvider>,
                ::std::string::String,
            >,
            secret_access_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyAwsDestination {
            fn default() -> Self {
                Self {
                    access_key_id: Ok(Default::default()),
                    provider: Ok(Default::default()),
                    secret_access_key: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyAwsDestination {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyAwsDestinationProvider>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyAwsDestination> for super::R2EnableSippyAwsDestination {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyAwsDestination,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    provider: value.provider?,
                    secret_access_key: value.secret_access_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyAwsDestination> for R2EnableSippyAwsDestination {
            fn from(value: super::R2EnableSippyAwsDestination) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    provider: Ok(value.provider),
                    secret_access_key: Ok(value.secret_access_key),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EnableSippyAwsDestinationProvider {
        #[serde(rename = "r2")]
        R2,
    }

    impl ::std::fmt::Display for R2EnableSippyAwsDestinationProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::R2 => f.write_str("r2"),
            }
        }
    }

    impl ::std::str::FromStr for R2EnableSippyAwsDestinationProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "r2" => Ok(Self::R2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EnableSippyAwsDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EnableSippyAwsDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EnableSippyAwsDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyAwsSource {
            access_key_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            bucket: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyAwsSourceProvider>,
                ::std::string::String,
            >,
            region: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            secret_access_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyAwsSource {
            fn default() -> Self {
                Self {
                    access_key_id: Ok(Default::default()),
                    bucket: Ok(Default::default()),
                    provider: Ok(Default::default()),
                    region: Ok(Default::default()),
                    secret_access_key: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyAwsSource {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyAwsSourceProvider>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
            pub fn region<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.region = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for region: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyAwsSource> for super::R2EnableSippyAwsSource {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyAwsSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    bucket: value.bucket?,
                    provider: value.provider?,
                    region: value.region?,
                    secret_access_key: value.secret_access_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyAwsSource> for R2EnableSippyAwsSource {
            fn from(value: super::R2EnableSippyAwsSource) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    bucket: Ok(value.bucket),
                    provider: Ok(value.provider),
                    region: Ok(value.region),
                    secret_access_key: Ok(value.secret_access_key),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EnableSippyAwsSourceProvider {
        #[serde(rename = "aws")]
        Aws,
    }

    impl ::std::fmt::Display for R2EnableSippyAwsSourceProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Aws => f.write_str("aws"),
            }
        }
    }

    impl ::std::str::FromStr for R2EnableSippyAwsSourceProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "aws" => Ok(Self::Aws),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EnableSippyAwsSourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EnableSippyAwsSourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EnableSippyAwsSourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyGcs {
            destination: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyGcsDestination>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyGcsSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyGcs {
            fn default() -> Self {
                Self {
                    destination: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyGcs {
            pub fn destination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyGcsDestination>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.destination = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destination: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2EnableSippyGcsSource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyGcs> for super::R2EnableSippyGcs {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyGcs,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    destination: value.destination?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyGcs> for R2EnableSippyGcs {
            fn from(value: super::R2EnableSippyGcs) -> Self {
                Self {
                    destination: Ok(value.destination),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyGcsDestination {
            access_key_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyGcsDestinationProvider>,
                ::std::string::String,
            >,
            secret_access_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyGcsDestination {
            fn default() -> Self {
                Self {
                    access_key_id: Ok(Default::default()),
                    provider: Ok(Default::default()),
                    secret_access_key: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyGcsDestination {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyGcsDestinationProvider>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyGcsDestination> for super::R2EnableSippyGcsDestination {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyGcsDestination,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    provider: value.provider?,
                    secret_access_key: value.secret_access_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyGcsDestination> for R2EnableSippyGcsDestination {
            fn from(value: super::R2EnableSippyGcsDestination) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    provider: Ok(value.provider),
                    secret_access_key: Ok(value.secret_access_key),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EnableSippyGcsDestinationProvider {
        #[serde(rename = "r2")]
        R2,
    }

    impl ::std::fmt::Display for R2EnableSippyGcsDestinationProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::R2 => f.write_str("r2"),
            }
        }
    }

    impl ::std::str::FromStr for R2EnableSippyGcsDestinationProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "r2" => Ok(Self::R2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EnableSippyGcsDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EnableSippyGcsDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EnableSippyGcsDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyGcsSource {
            bucket: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            client_email: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            private_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyGcsSourceProvider>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyGcsSource {
            fn default() -> Self {
                Self {
                    bucket: Ok(Default::default()),
                    client_email: Ok(Default::default()),
                    private_key: Ok(Default::default()),
                    provider: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyGcsSource {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn client_email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.client_email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for client_email: {e}"));
                self
            }
            pub fn private_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.private_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for private_key: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyGcsSourceProvider>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyGcsSource> for super::R2EnableSippyGcsSource {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyGcsSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    client_email: value.client_email?,
                    private_key: value.private_key?,
                    provider: value.provider?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyGcsSource> for R2EnableSippyGcsSource {
            fn from(value: super::R2EnableSippyGcsSource) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    client_email: Ok(value.client_email),
                    private_key: Ok(value.private_key),
                    provider: Ok(value.provider),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EnableSippyGcsSourceProvider {
        #[serde(rename = "gcs")]
        Gcs,
    }

    impl ::std::fmt::Display for R2EnableSippyGcsSourceProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Gcs => f.write_str("gcs"),
            }
        }
    }

    impl ::std::str::FromStr for R2EnableSippyGcsSourceProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "gcs" => Ok(Self::Gcs),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EnableSippyGcsSourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EnableSippyGcsSourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EnableSippyGcsSourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyS3 {
            destination: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyS3Destination>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyS3Source>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyS3 {
            fn default() -> Self {
                Self {
                    destination: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyS3 {
            pub fn destination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyS3Destination>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.destination = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destination: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2EnableSippyS3Source>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyS3> for super::R2EnableSippyS3 {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyS3,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    destination: value.destination?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyS3> for R2EnableSippyS3 {
            fn from(value: super::R2EnableSippyS3) -> Self {
                Self {
                    destination: Ok(value.destination),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyS3Destination {
            access_key_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyS3DestinationProvider>,
                ::std::string::String,
            >,
            secret_access_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyS3Destination {
            fn default() -> Self {
                Self {
                    access_key_id: Ok(Default::default()),
                    provider: Ok(Default::default()),
                    secret_access_key: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyS3Destination {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyS3DestinationProvider>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyS3Destination> for super::R2EnableSippyS3Destination {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyS3Destination,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    provider: value.provider?,
                    secret_access_key: value.secret_access_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyS3Destination> for R2EnableSippyS3Destination {
            fn from(value: super::R2EnableSippyS3Destination) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    provider: Ok(value.provider),
                    secret_access_key: Ok(value.secret_access_key),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EnableSippyS3DestinationProvider {
        #[serde(rename = "r2")]
        R2,
    }

    impl ::std::fmt::Display for R2EnableSippyS3DestinationProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::R2 => f.write_str("r2"),
            }
        }
    }

    impl ::std::str::FromStr for R2EnableSippyS3DestinationProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "r2" => Ok(Self::R2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EnableSippyS3DestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EnableSippyS3DestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EnableSippyS3DestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2EnableSippyS3Source {
            access_key_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            bucket_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2EnableSippyS3SourceProvider>,
                ::std::string::String,
            >,
            secret_access_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EnableSippyS3Source {
            fn default() -> Self {
                Self {
                    access_key_id: Ok(Default::default()),
                    bucket_url: Ok(Default::default()),
                    provider: Ok(Default::default()),
                    secret_access_key: Ok(Default::default()),
                }
            }
        }

        impl R2EnableSippyS3Source {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn bucket_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket_url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket_url: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2EnableSippyS3SourceProvider>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2EnableSippyS3Source> for super::R2EnableSippyS3Source {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EnableSippyS3Source,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    bucket_url: value.bucket_url?,
                    provider: value.provider?,
                    secret_access_key: value.secret_access_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2EnableSippyS3Source> for R2EnableSippyS3Source {
            fn from(value: super::R2EnableSippyS3Source) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    bucket_url: Ok(value.bucket_url),
                    provider: Ok(value.provider),
                    secret_access_key: Ok(value.secret_access_key),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2EnableSippyS3SourceProvider {
        #[serde(rename = "s3")]
        S3,
    }

    impl ::std::fmt::Display for R2EnableSippyS3SourceProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::S3 => f.write_str("s3"),
            }
        }
    }

    impl ::std::str::FromStr for R2EnableSippyS3SourceProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "s3" => Ok(Self::S3),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2EnableSippyS3SourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2EnableSippyS3SourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2EnableSippyS3SourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`R2Errors`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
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
    pub struct R2Errors(pub ::std::vec::Vec<R2ErrorsItem>);

    impl ::std::ops::Deref for R2Errors {
        type Target = ::std::vec::Vec<R2ErrorsItem>;
        fn deref(&self) -> &::std::vec::Vec<R2ErrorsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<R2Errors> for ::std::vec::Vec<R2ErrorsItem> {
        fn from(value: R2Errors) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<R2ErrorsItem>> for R2Errors {
        fn from(value: ::std::vec::Vec<R2ErrorsItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2ErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2ErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl R2ErrorsItem {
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

        impl ::std::convert::TryFrom<R2ErrorsItem> for super::R2ErrorsItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::R2ErrorsItem> for R2ErrorsItem {
            fn from(value: super::R2ErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2EventNotificationDeleteConfigBody {
            rule_ids: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2EventNotificationDeleteConfigBody {
            fn default() -> Self {
                Self {
                    rule_ids: Ok(Default::default()),
                }
            }
        }

        impl R2EventNotificationDeleteConfigBody {
            pub fn rule_ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.rule_ids = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rule_ids: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2EventNotificationDeleteConfigBody>
            for super::R2EventNotificationDeleteConfigBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2EventNotificationDeleteConfigBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    rule_ids: value.rule_ids?,
                })
            }
        }

        impl ::std::convert::From<super::R2EventNotificationDeleteConfigBody>
            for R2EventNotificationDeleteConfigBody
        {
            fn from(value: super::R2EventNotificationDeleteConfigBody) -> Self {
                Self {
                    rule_ids: Ok(value.rule_ids),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2GetCustomDomainResponse {
            ciphers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            domain: ::std::result::Result<::std::string::String, ::std::string::String>,
            enabled: ::std::result::Result<bool, ::std::string::String>,
            min_tls: ::std::result::Result<
                ::std::option::Option<super::R2GetCustomDomainResponseMinTls>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                super::R2GetCustomDomainResponseStatus,
                ::std::string::String,
            >,
            zone_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            zone_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2GetCustomDomainResponse {
            fn default() -> Self {
                Self {
                    ciphers: Ok(Default::default()),
                    domain: Err("no value supplied for domain".to_string()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    min_tls: Ok(Default::default()),
                    status: Err("no value supplied for status".to_string()),
                    zone_id: Ok(Default::default()),
                    zone_name: Ok(Default::default()),
                }
            }
        }

        impl R2GetCustomDomainResponse {
            pub fn ciphers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ciphers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ciphers: {e}"));
                self
            }
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn min_tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2GetCustomDomainResponseMinTls>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.min_tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for min_tls: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2GetCustomDomainResponseStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn zone_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.zone_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zone_id: {e}"));
                self
            }
            pub fn zone_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.zone_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zone_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2GetCustomDomainResponse> for super::R2GetCustomDomainResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2GetCustomDomainResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ciphers: value.ciphers?,
                    domain: value.domain?,
                    enabled: value.enabled?,
                    min_tls: value.min_tls?,
                    status: value.status?,
                    zone_id: value.zone_id?,
                    zone_name: value.zone_name?,
                })
            }
        }

        impl ::std::convert::From<super::R2GetCustomDomainResponse> for R2GetCustomDomainResponse {
            fn from(value: super::R2GetCustomDomainResponse) -> Self {
                Self {
                    ciphers: Ok(value.ciphers),
                    domain: Ok(value.domain),
                    enabled: Ok(value.enabled),
                    min_tls: Ok(value.min_tls),
                    status: Ok(value.status),
                    zone_id: Ok(value.zone_id),
                    zone_name: Ok(value.zone_name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2GetCustomDomainResponseMinTls {
        #[serde(rename = "1.0")]
        X10,
        #[serde(rename = "1.1")]
        X11,
        #[serde(rename = "1.2")]
        X12,
        #[serde(rename = "1.3")]
        X13,
    }

    impl ::std::fmt::Display for R2GetCustomDomainResponseMinTls {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X10 => f.write_str("1.0"),
                Self::X11 => f.write_str("1.1"),
                Self::X12 => f.write_str("1.2"),
                Self::X13 => f.write_str("1.3"),
            }
        }
    }

    impl ::std::str::FromStr for R2GetCustomDomainResponseMinTls {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "1.0" => Ok(Self::X10),
                "1.1" => Ok(Self::X11),
                "1.2" => Ok(Self::X12),
                "1.3" => Ok(Self::X13),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2GetCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2GetCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2GetCustomDomainResponseMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2GetCustomDomainResponseStatus {
            ownership: ::std::result::Result<
                super::R2GetCustomDomainResponseStatusOwnership,
                ::std::string::String,
            >,
            ssl: ::std::result::Result<
                super::R2GetCustomDomainResponseStatusSsl,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2GetCustomDomainResponseStatus {
            fn default() -> Self {
                Self {
                    ownership: Err("no value supplied for ownership".to_string()),
                    ssl: Err("no value supplied for ssl".to_string()),
                }
            }
        }

        impl R2GetCustomDomainResponseStatus {
            pub fn ownership<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2GetCustomDomainResponseStatusOwnership>,
                T::Error: ::std::fmt::Display,
            {
                self.ownership = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ownership: {e}"));
                self
            }
            pub fn ssl<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2GetCustomDomainResponseStatusSsl>,
                T::Error: ::std::fmt::Display,
            {
                self.ssl = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ssl: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2GetCustomDomainResponseStatus>
            for super::R2GetCustomDomainResponseStatus
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2GetCustomDomainResponseStatus,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ownership: value.ownership?,
                    ssl: value.ssl?,
                })
            }
        }

        impl ::std::convert::From<super::R2GetCustomDomainResponseStatus>
            for R2GetCustomDomainResponseStatus
        {
            fn from(value: super::R2GetCustomDomainResponseStatus) -> Self {
                Self {
                    ownership: Ok(value.ownership),
                    ssl: Ok(value.ssl),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2GetCustomDomainResponseStatusOwnership {
        #[serde(rename = "pending")]
        Pending,
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "deactivated")]
        Deactivated,
        #[serde(rename = "blocked")]
        Blocked,
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "unknown")]
        Unknown,
    }

    impl ::std::fmt::Display for R2GetCustomDomainResponseStatusOwnership {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Pending => f.write_str("pending"),
                Self::Active => f.write_str("active"),
                Self::Deactivated => f.write_str("deactivated"),
                Self::Blocked => f.write_str("blocked"),
                Self::Error => f.write_str("error"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }

    impl ::std::str::FromStr for R2GetCustomDomainResponseStatusOwnership {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "pending" => Ok(Self::Pending),
                "active" => Ok(Self::Active),
                "deactivated" => Ok(Self::Deactivated),
                "blocked" => Ok(Self::Blocked),
                "error" => Ok(Self::Error),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2GetCustomDomainResponseStatusOwnership {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2GetCustomDomainResponseStatusOwnership {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2GetCustomDomainResponseStatusOwnership {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleAgeCondition {
            max_age: ::std::result::Result<i64, ::std::string::String>,
            type_: ::std::result::Result<super::R2LifecycleAgeConditionType, ::std::string::String>,
        }

        impl ::std::default::Default for R2LifecycleAgeCondition {
            fn default() -> Self {
                Self {
                    max_age: Err("no value supplied for max_age".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl R2LifecycleAgeCondition {
            pub fn max_age<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.max_age = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for max_age: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LifecycleAgeConditionType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleAgeCondition> for super::R2LifecycleAgeCondition {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleAgeCondition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    max_age: value.max_age?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleAgeCondition> for R2LifecycleAgeCondition {
            fn from(value: super::R2LifecycleAgeCondition) -> Self {
                Self {
                    max_age: Ok(value.max_age),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2LifecycleAgeConditionType {
        Age,
    }

    impl ::std::fmt::Display for R2LifecycleAgeConditionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Age => f.write_str("Age"),
            }
        }
    }

    impl ::std::str::FromStr for R2LifecycleAgeConditionType {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "Age" => Ok(Self::Age),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2LifecycleAgeConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2LifecycleAgeConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2LifecycleAgeConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleConfig {
            rules: ::std::result::Result<
                ::std::vec::Vec<super::R2LifecycleRule>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2LifecycleConfig {
            fn default() -> Self {
                Self {
                    rules: Ok(Default::default()),
                }
            }
        }

        impl R2LifecycleConfig {
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2LifecycleRule>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleConfig> for super::R2LifecycleConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    rules: value.rules?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleConfig> for R2LifecycleConfig {
            fn from(value: super::R2LifecycleConfig) -> Self {
                Self {
                    rules: Ok(value.rules),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleDateCondition {
            date: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            type_:
                ::std::result::Result<super::R2LifecycleDateConditionType, ::std::string::String>,
        }

        impl ::std::default::Default for R2LifecycleDateCondition {
            fn default() -> Self {
                Self {
                    date: Err("no value supplied for date".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl R2LifecycleDateCondition {
            pub fn date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.date = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for date: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LifecycleDateConditionType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleDateCondition> for super::R2LifecycleDateCondition {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleDateCondition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    date: value.date?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleDateCondition> for R2LifecycleDateCondition {
            fn from(value: super::R2LifecycleDateCondition) -> Self {
                Self {
                    date: Ok(value.date),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2LifecycleDateConditionType {
        Date,
    }

    impl ::std::fmt::Display for R2LifecycleDateConditionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Date => f.write_str("Date"),
            }
        }
    }

    impl ::std::str::FromStr for R2LifecycleDateConditionType {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "Date" => Ok(Self::Date),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2LifecycleDateConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2LifecycleDateConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2LifecycleDateConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleRule {
            abort_multipart_uploads_transition: ::std::result::Result<
                ::std::option::Option<super::R2LifecycleRuleAbortMultipartUploadsTransition>,
                ::std::string::String,
            >,
            conditions:
                ::std::result::Result<super::R2LifecycleRuleConditions, ::std::string::String>,
            delete_objects_transition: ::std::result::Result<
                ::std::option::Option<super::R2LifecycleRuleDeleteObjectsTransition>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<bool, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            storage_class_transitions: ::std::result::Result<
                ::std::vec::Vec<super::R2LifecycleStorageTransition>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2LifecycleRule {
            fn default() -> Self {
                Self {
                    abort_multipart_uploads_transition: Ok(Default::default()),
                    conditions: Err("no value supplied for conditions".to_string()),
                    delete_objects_transition: Ok(Default::default()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    storage_class_transitions: Ok(Default::default()),
                }
            }
        }

        impl R2LifecycleRule {
            pub fn abort_multipart_uploads_transition<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2LifecycleRuleAbortMultipartUploadsTransition>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self . abort_multipart_uploads_transition = value . try_into () . map_err (| e | format ! ("error converting supplied value for abort_multipart_uploads_transition: {e}")) ;
                self
            }
            pub fn conditions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LifecycleRuleConditions>,
                T::Error: ::std::fmt::Display,
            {
                self.conditions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for conditions: {e}"));
                self
            }
            pub fn delete_objects_transition<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2LifecycleRuleDeleteObjectsTransition>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.delete_objects_transition = value.try_into().map_err(|e| {
                    format!("error converting supplied value for delete_objects_transition: {e}")
                });
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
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
            pub fn storage_class_transitions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2LifecycleStorageTransition>>,
                T::Error: ::std::fmt::Display,
            {
                self.storage_class_transitions = value.try_into().map_err(|e| {
                    format!("error converting supplied value for storage_class_transitions: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleRule> for super::R2LifecycleRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    abort_multipart_uploads_transition: value.abort_multipart_uploads_transition?,
                    conditions: value.conditions?,
                    delete_objects_transition: value.delete_objects_transition?,
                    enabled: value.enabled?,
                    id: value.id?,
                    storage_class_transitions: value.storage_class_transitions?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleRule> for R2LifecycleRule {
            fn from(value: super::R2LifecycleRule) -> Self {
                Self {
                    abort_multipart_uploads_transition: Ok(value.abort_multipart_uploads_transition),
                    conditions: Ok(value.conditions),
                    delete_objects_transition: Ok(value.delete_objects_transition),
                    enabled: Ok(value.enabled),
                    id: Ok(value.id),
                    storage_class_transitions: Ok(value.storage_class_transitions),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleRuleAbortMultipartUploadsTransition {
            condition: ::std::result::Result<
                ::std::option::Option<super::R2LifecycleAgeCondition>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2LifecycleRuleAbortMultipartUploadsTransition {
            fn default() -> Self {
                Self {
                    condition: Ok(Default::default()),
                }
            }
        }

        impl R2LifecycleRuleAbortMultipartUploadsTransition {
            pub fn condition<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2LifecycleAgeCondition>>,
                T::Error: ::std::fmt::Display,
            {
                self.condition = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for condition: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleRuleAbortMultipartUploadsTransition>
            for super::R2LifecycleRuleAbortMultipartUploadsTransition
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleRuleAbortMultipartUploadsTransition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    condition: value.condition?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleRuleAbortMultipartUploadsTransition>
            for R2LifecycleRuleAbortMultipartUploadsTransition
        {
            fn from(value: super::R2LifecycleRuleAbortMultipartUploadsTransition) -> Self {
                Self {
                    condition: Ok(value.condition),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleRuleConditions {
            prefix: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2LifecycleRuleConditions {
            fn default() -> Self {
                Self {
                    prefix: Err("no value supplied for prefix".to_string()),
                }
            }
        }

        impl R2LifecycleRuleConditions {
            pub fn prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefix: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleRuleConditions> for super::R2LifecycleRuleConditions {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleRuleConditions,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    prefix: value.prefix?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleRuleConditions> for R2LifecycleRuleConditions {
            fn from(value: super::R2LifecycleRuleConditions) -> Self {
                Self {
                    prefix: Ok(value.prefix),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleRuleDeleteObjectsTransition {
            condition: ::std::result::Result<
                ::std::option::Option<super::R2LifecycleRuleDeleteObjectsTransitionCondition>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2LifecycleRuleDeleteObjectsTransition {
            fn default() -> Self {
                Self {
                    condition: Ok(Default::default()),
                }
            }
        }

        impl R2LifecycleRuleDeleteObjectsTransition {
            pub fn condition<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2LifecycleRuleDeleteObjectsTransitionCondition>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.condition = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for condition: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleRuleDeleteObjectsTransition>
            for super::R2LifecycleRuleDeleteObjectsTransition
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleRuleDeleteObjectsTransition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    condition: value.condition?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleRuleDeleteObjectsTransition>
            for R2LifecycleRuleDeleteObjectsTransition
        {
            fn from(value: super::R2LifecycleRuleDeleteObjectsTransition) -> Self {
                Self {
                    condition: Ok(value.condition),
                }
            }
        }

    ///`R2LifecycleRuleDeleteObjectsTransitionCondition`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/r2_lifecycle-age-condition"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2_lifecycle-date-condition"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum R2LifecycleRuleDeleteObjectsTransitionCondition {
        AgeCondition(R2LifecycleAgeCondition),
        DateCondition(R2LifecycleDateCondition),
    }

    impl ::std::convert::From<R2LifecycleAgeCondition>
        for R2LifecycleRuleDeleteObjectsTransitionCondition
    {
        fn from(value: R2LifecycleAgeCondition) -> Self {
            Self::AgeCondition(value)
        }
    }

    impl ::std::convert::From<R2LifecycleDateCondition>
        for R2LifecycleRuleDeleteObjectsTransitionCondition
    {
        fn from(value: R2LifecycleDateCondition) -> Self {
            Self::DateCondition(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2LifecycleStorageTransition {
            condition: ::std::result::Result<
                super::R2LifecycleStorageTransitionCondition,
                ::std::string::String,
            >,
            storage_class: ::std::result::Result<
                super::R2LifecycleStorageTransitionStorageClass,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2LifecycleStorageTransition {
            fn default() -> Self {
                Self {
                    condition: Err("no value supplied for condition".to_string()),
                    storage_class: Err("no value supplied for storage_class".to_string()),
                }
            }
        }

        impl R2LifecycleStorageTransition {
            pub fn condition<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LifecycleStorageTransitionCondition>,
                T::Error: ::std::fmt::Display,
            {
                self.condition = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for condition: {e}"));
                self
            }
            pub fn storage_class<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LifecycleStorageTransitionStorageClass>,
                T::Error: ::std::fmt::Display,
            {
                self.storage_class = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for storage_class: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LifecycleStorageTransition> for super::R2LifecycleStorageTransition {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LifecycleStorageTransition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    condition: value.condition?,
                    storage_class: value.storage_class?,
                })
            }
        }

        impl ::std::convert::From<super::R2LifecycleStorageTransition> for R2LifecycleStorageTransition {
            fn from(value: super::R2LifecycleStorageTransition) -> Self {
                Self {
                    condition: Ok(value.condition),
                    storage_class: Ok(value.storage_class),
                }
            }
        }

    ///`R2LifecycleStorageTransitionCondition`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/r2_lifecycle-age-condition"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2_lifecycle-date-condition"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum R2LifecycleStorageTransitionCondition {
        AgeCondition(R2LifecycleAgeCondition),
        DateCondition(R2LifecycleDateCondition),
    }

    impl ::std::convert::From<R2LifecycleAgeCondition> for R2LifecycleStorageTransitionCondition {
        fn from(value: R2LifecycleAgeCondition) -> Self {
            Self::AgeCondition(value)
        }
    }

    impl ::std::convert::From<R2LifecycleDateCondition> for R2LifecycleStorageTransitionCondition {
        fn from(value: R2LifecycleDateCondition) -> Self {
            Self::DateCondition(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2ListCustomDomainsResponse {
            domains: ::std::result::Result<
                ::std::vec::Vec<super::R2ListCustomDomainsResponseDomainsItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2ListCustomDomainsResponse {
            fn default() -> Self {
                Self {
                    domains: Err("no value supplied for domains".to_string()),
                }
            }
        }

        impl R2ListCustomDomainsResponse {
            pub fn domains<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::R2ListCustomDomainsResponseDomainsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.domains = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domains: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2ListCustomDomainsResponse> for super::R2ListCustomDomainsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ListCustomDomainsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    domains: value.domains?,
                })
            }
        }

        impl ::std::convert::From<super::R2ListCustomDomainsResponse> for R2ListCustomDomainsResponse {
            fn from(value: super::R2ListCustomDomainsResponse) -> Self {
                Self {
                    domains: Ok(value.domains),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2ListCustomDomainsResponseDomainsItem {
            ciphers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            domain: ::std::result::Result<::std::string::String, ::std::string::String>,
            enabled: ::std::result::Result<bool, ::std::string::String>,
            min_tls: ::std::result::Result<
                ::std::option::Option<super::R2ListCustomDomainsResponseDomainsItemMinTls>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                super::R2ListCustomDomainsResponseDomainsItemStatus,
                ::std::string::String,
            >,
            zone_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            zone_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2ListCustomDomainsResponseDomainsItem {
            fn default() -> Self {
                Self {
                    ciphers: Ok(Default::default()),
                    domain: Err("no value supplied for domain".to_string()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    min_tls: Ok(Default::default()),
                    status: Err("no value supplied for status".to_string()),
                    zone_id: Ok(Default::default()),
                    zone_name: Ok(Default::default()),
                }
            }
        }

        impl R2ListCustomDomainsResponseDomainsItem {
            pub fn ciphers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ciphers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ciphers: {e}"));
                self
            }
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn min_tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2ListCustomDomainsResponseDomainsItemMinTls>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.min_tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for min_tls: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2ListCustomDomainsResponseDomainsItemStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn zone_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.zone_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zone_id: {e}"));
                self
            }
            pub fn zone_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.zone_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zone_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2ListCustomDomainsResponseDomainsItem>
            for super::R2ListCustomDomainsResponseDomainsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ListCustomDomainsResponseDomainsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ciphers: value.ciphers?,
                    domain: value.domain?,
                    enabled: value.enabled?,
                    min_tls: value.min_tls?,
                    status: value.status?,
                    zone_id: value.zone_id?,
                    zone_name: value.zone_name?,
                })
            }
        }

        impl ::std::convert::From<super::R2ListCustomDomainsResponseDomainsItem>
            for R2ListCustomDomainsResponseDomainsItem
        {
            fn from(value: super::R2ListCustomDomainsResponseDomainsItem) -> Self {
                Self {
                    ciphers: Ok(value.ciphers),
                    domain: Ok(value.domain),
                    enabled: Ok(value.enabled),
                    min_tls: Ok(value.min_tls),
                    status: Ok(value.status),
                    zone_id: Ok(value.zone_id),
                    zone_name: Ok(value.zone_name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2ListCustomDomainsResponseDomainsItemMinTls {
        #[serde(rename = "1.0")]
        X10,
        #[serde(rename = "1.1")]
        X11,
        #[serde(rename = "1.2")]
        X12,
        #[serde(rename = "1.3")]
        X13,
    }

    impl ::std::fmt::Display for R2ListCustomDomainsResponseDomainsItemMinTls {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X10 => f.write_str("1.0"),
                Self::X11 => f.write_str("1.1"),
                Self::X12 => f.write_str("1.2"),
                Self::X13 => f.write_str("1.3"),
            }
        }
    }

    impl ::std::str::FromStr for R2ListCustomDomainsResponseDomainsItemMinTls {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "1.0" => Ok(Self::X10),
                "1.1" => Ok(Self::X11),
                "1.2" => Ok(Self::X12),
                "1.3" => Ok(Self::X13),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2ListCustomDomainsResponseDomainsItemMinTls {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2ListCustomDomainsResponseDomainsItemStatus {
            ownership: ::std::result::Result<
                super::R2ListCustomDomainsResponseDomainsItemStatusOwnership,
                ::std::string::String,
            >,
            ssl: ::std::result::Result<
                super::R2ListCustomDomainsResponseDomainsItemStatusSsl,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2ListCustomDomainsResponseDomainsItemStatus {
            fn default() -> Self {
                Self {
                    ownership: Err("no value supplied for ownership".to_string()),
                    ssl: Err("no value supplied for ssl".to_string()),
                }
            }
        }

        impl R2ListCustomDomainsResponseDomainsItemStatus {
            pub fn ownership<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::R2ListCustomDomainsResponseDomainsItemStatusOwnership,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ownership = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ownership: {e}"));
                self
            }
            pub fn ssl<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2ListCustomDomainsResponseDomainsItemStatusSsl>,
                T::Error: ::std::fmt::Display,
            {
                self.ssl = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ssl: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2ListCustomDomainsResponseDomainsItemStatus>
            for super::R2ListCustomDomainsResponseDomainsItemStatus
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ListCustomDomainsResponseDomainsItemStatus,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ownership: value.ownership?,
                    ssl: value.ssl?,
                })
            }
        }

        impl ::std::convert::From<super::R2ListCustomDomainsResponseDomainsItemStatus>
            for R2ListCustomDomainsResponseDomainsItemStatus
        {
            fn from(value: super::R2ListCustomDomainsResponseDomainsItemStatus) -> Self {
                Self {
                    ownership: Ok(value.ownership),
                    ssl: Ok(value.ssl),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2ListCustomDomainsResponseDomainsItemStatusOwnership {
        #[serde(rename = "pending")]
        Pending,
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "deactivated")]
        Deactivated,
        #[serde(rename = "blocked")]
        Blocked,
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "unknown")]
        Unknown,
    }

    impl ::std::fmt::Display for R2ListCustomDomainsResponseDomainsItemStatusOwnership {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Pending => f.write_str("pending"),
                Self::Active => f.write_str("active"),
                Self::Deactivated => f.write_str("deactivated"),
                Self::Blocked => f.write_str("blocked"),
                Self::Error => f.write_str("error"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }

    impl ::std::str::FromStr for R2ListCustomDomainsResponseDomainsItemStatusOwnership {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "pending" => Ok(Self::Pending),
                "active" => Ok(Self::Active),
                "deactivated" => Ok(Self::Deactivated),
                "blocked" => Ok(Self::Blocked),
                "error" => Ok(Self::Error),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2ListCustomDomainsResponseDomainsItemStatusOwnership {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2LocalUploadsConfiguration {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for R2LocalUploadsConfiguration {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl R2LocalUploadsConfiguration {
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

        impl ::std::convert::TryFrom<R2LocalUploadsConfiguration> for super::R2LocalUploadsConfiguration {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LocalUploadsConfiguration,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::R2LocalUploadsConfiguration> for R2LocalUploadsConfiguration {
            fn from(value: super::R2LocalUploadsConfiguration) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2LockRuleAgeCondition {
            max_age_seconds: ::std::result::Result<i64, ::std::string::String>,
            type_: ::std::result::Result<super::R2LockRuleAgeConditionType, ::std::string::String>,
        }

        impl ::std::default::Default for R2LockRuleAgeCondition {
            fn default() -> Self {
                Self {
                    max_age_seconds: Err("no value supplied for max_age_seconds".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl R2LockRuleAgeCondition {
            pub fn max_age_seconds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.max_age_seconds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for max_age_seconds: {e}")
                });
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LockRuleAgeConditionType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LockRuleAgeCondition> for super::R2LockRuleAgeCondition {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LockRuleAgeCondition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    max_age_seconds: value.max_age_seconds?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::R2LockRuleAgeCondition> for R2LockRuleAgeCondition {
            fn from(value: super::R2LockRuleAgeCondition) -> Self {
                Self {
                    max_age_seconds: Ok(value.max_age_seconds),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2LockRuleAgeConditionType {
        Age,
    }

    impl ::std::fmt::Display for R2LockRuleAgeConditionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Age => f.write_str("Age"),
            }
        }
    }

    impl ::std::str::FromStr for R2LockRuleAgeConditionType {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "Age" => Ok(Self::Age),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2LockRuleAgeConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2LockRuleAgeConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2LockRuleAgeConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2LockRuleDateCondition {
            date: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<super::R2LockRuleDateConditionType, ::std::string::String>,
        }

        impl ::std::default::Default for R2LockRuleDateCondition {
            fn default() -> Self {
                Self {
                    date: Err("no value supplied for date".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl R2LockRuleDateCondition {
            pub fn date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.date = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for date: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LockRuleDateConditionType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LockRuleDateCondition> for super::R2LockRuleDateCondition {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LockRuleDateCondition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    date: value.date?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::R2LockRuleDateCondition> for R2LockRuleDateCondition {
            fn from(value: super::R2LockRuleDateCondition) -> Self {
                Self {
                    date: Ok(value.date),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2LockRuleDateConditionType {
        Date,
    }

    impl ::std::fmt::Display for R2LockRuleDateConditionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Date => f.write_str("Date"),
            }
        }
    }

    impl ::std::str::FromStr for R2LockRuleDateConditionType {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "Date" => Ok(Self::Date),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2LockRuleDateConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2LockRuleDateConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2LockRuleDateConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2LockRuleIndefiniteCondition {
            type_: ::std::result::Result<
                super::R2LockRuleIndefiniteConditionType,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2LockRuleIndefiniteCondition {
            fn default() -> Self {
                Self {
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl R2LockRuleIndefiniteCondition {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2LockRuleIndefiniteConditionType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2LockRuleIndefiniteCondition>
            for super::R2LockRuleIndefiniteCondition
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2LockRuleIndefiniteCondition,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::R2LockRuleIndefiniteCondition> for R2LockRuleIndefiniteCondition {
            fn from(value: super::R2LockRuleIndefiniteCondition) -> Self {
                Self {
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2LockRuleIndefiniteConditionType {
        Indefinite,
    }

    impl ::std::fmt::Display for R2LockRuleIndefiniteConditionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Indefinite => f.write_str("Indefinite"),
            }
        }
    }

    impl ::std::str::FromStr for R2LockRuleIndefiniteConditionType {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "Indefinite" => Ok(Self::Indefinite),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2LockRuleIndefiniteConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2LockRuleIndefiniteConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2LockRuleIndefiniteConditionType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2ManagedDomainResponse {
            bucket_id: ::std::result::Result<
                super::R2ManagedDomainResponseBucketId,
                ::std::string::String,
            >,
            domain: ::std::result::Result<::std::string::String, ::std::string::String>,
            enabled: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for R2ManagedDomainResponse {
            fn default() -> Self {
                Self {
                    bucket_id: Err("no value supplied for bucket_id".to_string()),
                    domain: Err("no value supplied for domain".to_string()),
                    enabled: Err("no value supplied for enabled".to_string()),
                }
            }
        }

        impl R2ManagedDomainResponse {
            pub fn bucket_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2ManagedDomainResponseBucketId>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket_id: {e}"));
                self
            }
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2ManagedDomainResponse> for super::R2ManagedDomainResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ManagedDomainResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket_id: value.bucket_id?,
                    domain: value.domain?,
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::R2ManagedDomainResponse> for R2ManagedDomainResponse {
            fn from(value: super::R2ManagedDomainResponse) -> Self {
                Self {
                    bucket_id: Ok(value.bucket_id),
                    domain: Ok(value.domain),
                    enabled: Ok(value.enabled),
                }
            }
        }

    ///Bucket ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Bucket ID.",
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2ManagedDomainResponseBucketId(::std::string::String);

    impl ::std::ops::Deref for R2ManagedDomainResponseBucketId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2ManagedDomainResponseBucketId> for ::std::string::String {
        fn from(value: R2ManagedDomainResponseBucketId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2ManagedDomainResponseBucketId {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2ManagedDomainResponseBucketId {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2ManagedDomainResponseBucketId {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2ManagedDomainResponseBucketId {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2ManagedDomainResponseBucketId {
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

    ///`R2Messages`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2Messages(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for R2Messages {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<R2Messages> for ::std::vec::Vec<::std::string::String> {
        fn from(value: R2Messages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for R2Messages {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2ObjectSizeMetrics {
            metadata_size: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            objects: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            payload_size: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for R2ObjectSizeMetrics {
            fn default() -> Self {
                Self {
                    metadata_size: Ok(Default::default()),
                    objects: Ok(Default::default()),
                    payload_size: Ok(Default::default()),
                }
            }
        }

        impl R2ObjectSizeMetrics {
            pub fn metadata_size<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata_size = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata_size: {e}"));
                self
            }
            pub fn objects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.objects = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for objects: {e}"));
                self
            }
            pub fn payload_size<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.payload_size = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for payload_size: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2ObjectSizeMetrics> for super::R2ObjectSizeMetrics {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ObjectSizeMetrics,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    metadata_size: value.metadata_size?,
                    objects: value.objects?,
                    payload_size: value.payload_size?,
                })
            }
        }

        impl ::std::convert::From<super::R2ObjectSizeMetrics> for R2ObjectSizeMetrics {
            fn from(value: super::R2ObjectSizeMetrics) -> Self {
                Self {
                    metadata_size: Ok(value.metadata_size),
                    objects: Ok(value.objects),
                    payload_size: Ok(value.payload_size),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2PutBucketCorsPolicyBody {
            rules: ::std::result::Result<::std::vec::Vec<super::R2CorsRule>, ::std::string::String>,
        }

        impl ::std::default::Default for R2PutBucketCorsPolicyBody {
            fn default() -> Self {
                Self {
                    rules: Ok(Default::default()),
                }
            }
        }

        impl R2PutBucketCorsPolicyBody {
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2CorsRule>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2PutBucketCorsPolicyBody> for super::R2PutBucketCorsPolicyBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2PutBucketCorsPolicyBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    rules: value.rules?,
                })
            }
        }

        impl ::std::convert::From<super::R2PutBucketCorsPolicyBody> for R2PutBucketCorsPolicyBody {
            fn from(value: super::R2PutBucketCorsPolicyBody) -> Self {
                Self {
                    rules: Ok(value.rules),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2PutBucketLifecycleConfigurationBody {
            rules: ::std::result::Result<
                ::std::vec::Vec<super::R2LifecycleRule>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2PutBucketLifecycleConfigurationBody {
            fn default() -> Self {
                Self {
                    rules: Ok(Default::default()),
                }
            }
        }

        impl R2PutBucketLifecycleConfigurationBody {
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2LifecycleRule>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2PutBucketLifecycleConfigurationBody>
            for super::R2PutBucketLifecycleConfigurationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2PutBucketLifecycleConfigurationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    rules: value.rules?,
                })
            }
        }

        impl ::std::convert::From<super::R2PutBucketLifecycleConfigurationBody>
            for R2PutBucketLifecycleConfigurationBody
        {
            fn from(value: super::R2PutBucketLifecycleConfigurationBody) -> Self {
                Self {
                    rules: Ok(value.rules),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2PutBucketLocalUploadsConfigurationBody {
            enabled: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for R2PutBucketLocalUploadsConfigurationBody {
            fn default() -> Self {
                Self {
                    enabled: Err("no value supplied for enabled".to_string()),
                }
            }
        }

        impl R2PutBucketLocalUploadsConfigurationBody {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2PutBucketLocalUploadsConfigurationBody>
            for super::R2PutBucketLocalUploadsConfigurationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2PutBucketLocalUploadsConfigurationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::R2PutBucketLocalUploadsConfigurationBody>
            for R2PutBucketLocalUploadsConfigurationBody
        {
            fn from(value: super::R2PutBucketLocalUploadsConfigurationBody) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2PutBucketLockConfigurationBody {
            rules: ::std::result::Result<
                ::std::vec::Vec<super::R2BucketLockRule>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2PutBucketLockConfigurationBody {
            fn default() -> Self {
                Self {
                    rules: Ok(Default::default()),
                }
            }
        }

        impl R2PutBucketLockConfigurationBody {
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2BucketLockRule>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2PutBucketLockConfigurationBody>
            for super::R2PutBucketLockConfigurationBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2PutBucketLockConfigurationBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    rules: value.rules?,
                })
            }
        }

        impl ::std::convert::From<super::R2PutBucketLockConfigurationBody>
            for R2PutBucketLockConfigurationBody
        {
            fn from(value: super::R2PutBucketLockConfigurationBody) -> Self {
                Self {
                    rules: Ok(value.rules),
                }
            }
        }

    ///`R2PutBucketSippyConfigBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/r2_enable_sippy_aws"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2_enable_sippy_gcs"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2_enable_sippy_s3"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum R2PutBucketSippyConfigBody {
        Aws(R2EnableSippyAws),
        Gcs(R2EnableSippyGcs),
        S3(R2EnableSippyS3),
    }

    impl ::std::convert::From<R2EnableSippyAws> for R2PutBucketSippyConfigBody {
        fn from(value: R2EnableSippyAws) -> Self {
            Self::Aws(value)
        }
    }

    impl ::std::convert::From<R2EnableSippyGcs> for R2PutBucketSippyConfigBody {
        fn from(value: R2EnableSippyGcs) -> Self {
            Self::Gcs(value)
        }
    }

    impl ::std::convert::From<R2EnableSippyS3> for R2PutBucketSippyConfigBody {
        fn from(value: R2EnableSippyS3) -> Self {
            Self::S3(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2PutEventNotificationConfigBody {
            rules: ::std::result::Result<::std::vec::Vec<super::R2Rule>, ::std::string::String>,
        }

        impl ::std::default::Default for R2PutEventNotificationConfigBody {
            fn default() -> Self {
                Self {
                    rules: Err("no value supplied for rules".to_string()),
                }
            }
        }

        impl R2PutEventNotificationConfigBody {
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2Rule>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2PutEventNotificationConfigBody>
            for super::R2PutEventNotificationConfigBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2PutEventNotificationConfigBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    rules: value.rules?,
                })
            }
        }

        impl ::std::convert::From<super::R2PutEventNotificationConfigBody>
            for R2PutEventNotificationConfigBody
        {
            fn from(value: super::R2PutEventNotificationConfigBody) -> Self {
                Self {
                    rules: Ok(value.rules),
                }
            }
        }

    ///Queue ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Queue ID.",
    ///  "examples": [
    ///    "11111aa1-11aa-111a-a1a1-a1a111a11a11"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct R2QueueIdentifier(::std::string::String);

    impl ::std::ops::Deref for R2QueueIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<R2QueueIdentifier> for ::std::string::String {
        fn from(value: R2QueueIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for R2QueueIdentifier {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for R2QueueIdentifier {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2QueueIdentifier {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2QueueIdentifier {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for R2QueueIdentifier {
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
        pub struct R2QueuesConfig {
            queue_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            queue_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            rules: ::std::result::Result<
                ::std::vec::Vec<super::R2QueuesConfigRulesItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2QueuesConfig {
            fn default() -> Self {
                Self {
                    queue_id: Ok(Default::default()),
                    queue_name: Ok(Default::default()),
                    rules: Ok(Default::default()),
                }
            }
        }

        impl R2QueuesConfig {
            pub fn queue_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.queue_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for queue_id: {e}"));
                self
            }
            pub fn queue_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.queue_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for queue_name: {e}"));
                self
            }
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::R2QueuesConfigRulesItem>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2QueuesConfig> for super::R2QueuesConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2QueuesConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    queue_id: value.queue_id?,
                    queue_name: value.queue_name?,
                    rules: value.rules?,
                })
            }
        }

        impl ::std::convert::From<super::R2QueuesConfig> for R2QueuesConfig {
            fn from(value: super::R2QueuesConfig) -> Self {
                Self {
                    queue_id: Ok(value.queue_id),
                    queue_name: Ok(value.queue_name),
                    rules: Ok(value.rules),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2QueuesConfigRulesItem {
            actions: ::std::result::Result<Vec<super::R2R2Action>, ::std::string::String>,
            created_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            prefix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            rule_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            suffix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2QueuesConfigRulesItem {
            fn default() -> Self {
                Self {
                    actions: Err("no value supplied for actions".to_string()),
                    created_at: Ok(Default::default()),
                    description: Ok(Default::default()),
                    prefix: Ok(Default::default()),
                    rule_id: Ok(Default::default()),
                    suffix: Ok(Default::default()),
                }
            }
        }

        impl R2QueuesConfigRulesItem {
            pub fn actions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<Vec<super::R2R2Action>>,
                T::Error: ::std::fmt::Display,
            {
                self.actions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for actions: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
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
            pub fn prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefix: {e}"));
                self
            }
            pub fn rule_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.rule_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rule_id: {e}"));
                self
            }
            pub fn suffix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.suffix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suffix: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2QueuesConfigRulesItem> for super::R2QueuesConfigRulesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2QueuesConfigRulesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    actions: value.actions?,
                    created_at: value.created_at?,
                    description: value.description?,
                    prefix: value.prefix?,
                    rule_id: value.rule_id?,
                    suffix: value.suffix?,
                })
            }
        }

        impl ::std::convert::From<super::R2QueuesConfigRulesItem> for R2QueuesConfigRulesItem {
            fn from(value: super::R2QueuesConfigRulesItem) -> Self {
                Self {
                    actions: Ok(value.actions),
                    created_at: Ok(value.created_at),
                    description: Ok(value.description),
                    prefix: Ok(value.prefix),
                    rule_id: Ok(value.rule_id),
                    suffix: Ok(value.suffix),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2R2Action {
        PutObject,
        CopyObject,
        DeleteObject,
        CompleteMultipartUpload,
        LifecycleDeletion,
    }

    impl ::std::fmt::Display for R2R2Action {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PutObject => f.write_str("PutObject"),
                Self::CopyObject => f.write_str("CopyObject"),
                Self::DeleteObject => f.write_str("DeleteObject"),
                Self::CompleteMultipartUpload => f.write_str("CompleteMultipartUpload"),
                Self::LifecycleDeletion => f.write_str("LifecycleDeletion"),
            }
        }
    }

    impl ::std::str::FromStr for R2R2Action {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "PutObject" => Ok(Self::PutObject),
                "CopyObject" => Ok(Self::CopyObject),
                "DeleteObject" => Ok(Self::DeleteObject),
                "CompleteMultipartUpload" => Ok(Self::CompleteMultipartUpload),
                "LifecycleDeletion" => Ok(Self::LifecycleDeletion),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2R2Action {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2R2Action {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2R2Action {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2RemoveCustomDomainResponse {
            domain: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2RemoveCustomDomainResponse {
            fn default() -> Self {
                Self {
                    domain: Err("no value supplied for domain".to_string()),
                }
            }
        }

        impl R2RemoveCustomDomainResponse {
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2RemoveCustomDomainResponse> for super::R2RemoveCustomDomainResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2RemoveCustomDomainResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    domain: value.domain?,
                })
            }
        }

        impl ::std::convert::From<super::R2RemoveCustomDomainResponse> for R2RemoveCustomDomainResponse {
            fn from(value: super::R2RemoveCustomDomainResponse) -> Self {
                Self {
                    domain: Ok(value.domain),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2ResultInfo {
            cursor: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for R2ResultInfo {
            fn default() -> Self {
                Self {
                    cursor: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                }
            }
        }

        impl R2ResultInfo {
            pub fn cursor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cursor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cursor: {e}"));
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
        }

        impl ::std::convert::TryFrom<R2ResultInfo> for super::R2ResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2ResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cursor: value.cursor?,
                    per_page: value.per_page?,
                })
            }
        }

        impl ::std::convert::From<super::R2ResultInfo> for R2ResultInfo {
            fn from(value: super::R2ResultInfo) -> Self {
                Self {
                    cursor: Ok(value.cursor),
                    per_page: Ok(value.per_page),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2Rule {
            actions: ::std::result::Result<Vec<super::R2R2Action>, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            prefix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            suffix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2Rule {
            fn default() -> Self {
                Self {
                    actions: Err("no value supplied for actions".to_string()),
                    description: Ok(Default::default()),
                    prefix: Ok(Default::default()),
                    suffix: Ok(Default::default()),
                }
            }
        }

        impl R2Rule {
            pub fn actions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<Vec<super::R2R2Action>>,
                T::Error: ::std::fmt::Display,
            {
                self.actions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for actions: {e}"));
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
            pub fn prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefix: {e}"));
                self
            }
            pub fn suffix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.suffix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suffix: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2Rule> for super::R2Rule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2Rule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    actions: value.actions?,
                    description: value.description?,
                    prefix: value.prefix?,
                    suffix: value.suffix?,
                })
            }
        }

        impl ::std::convert::From<super::R2Rule> for R2Rule {
            fn from(value: super::R2Rule) -> Self {
                Self {
                    actions: Ok(value.actions),
                    description: Ok(value.description),
                    prefix: Ok(value.prefix),
                    suffix: Ok(value.suffix),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2Sippy {
            destination: ::std::result::Result<
                ::std::option::Option<super::R2SippyDestination>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::R2SippySource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2Sippy {
            fn default() -> Self {
                Self {
                    destination: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl R2Sippy {
            pub fn destination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SippyDestination>>,
                T::Error: ::std::fmt::Display,
            {
                self.destination = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destination: {e}"));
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SippySource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2Sippy> for super::R2Sippy {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2Sippy,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    destination: value.destination?,
                    enabled: value.enabled?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::R2Sippy> for R2Sippy {
            fn from(value: super::R2Sippy) -> Self {
                Self {
                    destination: Ok(value.destination),
                    enabled: Ok(value.enabled),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2SippyDestination {
            access_key_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            account: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            bucket: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2SippyDestinationProvider>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2SippyDestination {
            fn default() -> Self {
                Self {
                    access_key_id: Ok(Default::default()),
                    account: Ok(Default::default()),
                    bucket: Ok(Default::default()),
                    provider: Ok(Default::default()),
                }
            }
        }

        impl R2SippyDestination {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn account<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.account = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account: {e}"));
                self
            }
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2SippyDestinationProvider>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SippyDestination> for super::R2SippyDestination {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SippyDestination,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    account: value.account?,
                    bucket: value.bucket?,
                    provider: value.provider?,
                })
            }
        }

        impl ::std::convert::From<super::R2SippyDestination> for R2SippyDestination {
            fn from(value: super::R2SippyDestination) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    account: Ok(value.account),
                    bucket: Ok(value.bucket),
                    provider: Ok(value.provider),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SippyDestinationProvider {
        #[serde(rename = "r2")]
        R2,
    }

    impl ::std::fmt::Display for R2SippyDestinationProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::R2 => f.write_str("r2"),
            }
        }
    }

    impl ::std::str::FromStr for R2SippyDestinationProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "r2" => Ok(Self::R2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SippyDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2SippyDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2SippyDestinationProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SippySource {
            bucket: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            bucket_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provider: ::std::result::Result<
                ::std::option::Option<super::R2SippySourceProvider>,
                ::std::string::String,
            >,
            region: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2SippySource {
            fn default() -> Self {
                Self {
                    bucket: Ok(Default::default()),
                    bucket_url: Ok(Default::default()),
                    provider: Ok(Default::default()),
                    region: Ok(Default::default()),
                }
            }
        }

        impl R2SippySource {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn bucket_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket_url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket_url: {e}"));
                self
            }
            pub fn provider<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SippySourceProvider>>,
                T::Error: ::std::fmt::Display,
            {
                self.provider = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for provider: {e}"));
                self
            }
            pub fn region<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.region = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for region: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SippySource> for super::R2SippySource {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SippySource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    bucket_url: value.bucket_url?,
                    provider: value.provider?,
                    region: value.region?,
                })
            }
        }

        impl ::std::convert::From<super::R2SippySource> for R2SippySource {
            fn from(value: super::R2SippySource) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    bucket_url: Ok(value.bucket_url),
                    provider: Ok(value.provider),
                    region: Ok(value.region),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SippySourceProvider {
        #[serde(rename = "aws")]
        Aws,
        #[serde(rename = "gcs")]
        Gcs,
        #[serde(rename = "s3")]
        S3,
    }

    impl ::std::fmt::Display for R2SippySourceProvider {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Aws => f.write_str("aws"),
                Self::Gcs => f.write_str("gcs"),
                Self::S3 => f.write_str("s3"),
            }
        }
    }

    impl ::std::str::FromStr for R2SippySourceProvider {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "aws" => Ok(Self::Aws),
                "gcs" => Ok(Self::Gcs),
                "s3" => Ok(Self::S3),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SippySourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2SippySourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2SippySourceProvider {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`R2SlurperApiV4Error`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    [
    ///      {
    ///        "code": 7003,
    ///        "message": "No route for the URI"
    ///      }
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "minLength": 1,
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
    ///        "minimum": 1000.0,
    ///        "x-auditable": true
    ///      },
    ///      "message": {
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2SlurperApiV4Error(pub ::std::vec::Vec<R2SlurperApiV4ErrorItem>);

    impl ::std::ops::Deref for R2SlurperApiV4Error {
        type Target = ::std::vec::Vec<R2SlurperApiV4ErrorItem>;
        fn deref(&self) -> &::std::vec::Vec<R2SlurperApiV4ErrorItem> {
            &self.0
        }
    }

    impl ::std::convert::From<R2SlurperApiV4Error> for ::std::vec::Vec<R2SlurperApiV4ErrorItem> {
        fn from(value: R2SlurperApiV4Error) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<R2SlurperApiV4ErrorItem>> for R2SlurperApiV4Error {
        fn from(value: ::std::vec::Vec<R2SlurperApiV4ErrorItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperApiV4ErrorItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperApiV4ErrorItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl R2SlurperApiV4ErrorItem {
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

        impl ::std::convert::TryFrom<R2SlurperApiV4ErrorItem> for super::R2SlurperApiV4ErrorItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperApiV4ErrorItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperApiV4ErrorItem> for R2SlurperApiV4ErrorItem {
            fn from(value: super::R2SlurperApiV4ErrorItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2SlurperApiV4Failure {
            errors: ::std::result::Result<
                ::std::option::Option<super::R2SlurperApiV4Error>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::option::Option<super::R2SlurperApiV4Message>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperApiV4Failure {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl R2SlurperApiV4Failure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperApiV4Error>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperApiV4Message>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperApiV4Failure> for super::R2SlurperApiV4Failure {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperApiV4Failure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperApiV4Failure> for R2SlurperApiV4Failure {
            fn from(value: super::R2SlurperApiV4Failure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

    ///`R2SlurperApiV4Message`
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
    ///    "type": "string",
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct R2SlurperApiV4Message(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for R2SlurperApiV4Message {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<R2SlurperApiV4Message> for ::std::vec::Vec<::std::string::String> {
        fn from(value: R2SlurperApiV4Message) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for R2SlurperApiV4Message {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperApiV4Success {
            errors: ::std::result::Result<
                ::std::option::Option<super::R2SlurperApiV4Error>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::option::Option<super::R2SlurperApiV4Message>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperApiV4Success {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl R2SlurperApiV4Success {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperApiV4Error>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperApiV4Message>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperApiV4Success> for super::R2SlurperApiV4Success {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperApiV4Success,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperApiV4Success> for R2SlurperApiV4Success {
            fn from(value: super::R2SlurperApiV4Success) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2SlurperConnectivityResponse {
            connectivity_status: ::std::result::Result<
                ::std::option::Option<super::R2SlurperConnectivityResponseConnectivityStatus>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2SlurperConnectivityResponse {
            fn default() -> Self {
                Self {
                    connectivity_status: Ok(Default::default()),
                }
            }
        }

        impl R2SlurperConnectivityResponse {
            pub fn connectivity_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2SlurperConnectivityResponseConnectivityStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.connectivity_status = value.try_into().map_err(|e| {
                    format!("error converting supplied value for connectivity_status: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperConnectivityResponse>
            for super::R2SlurperConnectivityResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperConnectivityResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connectivity_status: value.connectivity_status?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperConnectivityResponse> for R2SlurperConnectivityResponse {
            fn from(value: super::R2SlurperConnectivityResponse) -> Self {
                Self {
                    connectivity_status: Ok(value.connectivity_status),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SlurperConnectivityResponseConnectivityStatus {
        #[serde(rename = "success")]
        Success,
        #[serde(rename = "error")]
        Error,
    }

    impl ::std::fmt::Display for R2SlurperConnectivityResponseConnectivityStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Success => f.write_str("success"),
                Self::Error => f.write_str("error"),
            }
        }
    }

    impl ::std::str::FromStr for R2SlurperConnectivityResponseConnectivityStatus {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "success" => Ok(Self::Success),
                "error" => Ok(Self::Error),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SlurperConnectivityResponseConnectivityStatus {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperCreateJobRequest {
            overwrite: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::R2SlurperSourceJobSchema>,
                ::std::string::String,
            >,
            target: ::std::result::Result<
                ::std::option::Option<super::R2SlurperR2TargetSchema>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2SlurperCreateJobRequest {
            fn default() -> Self {
                Self {
                    overwrite: Ok(Default::default()),
                    source: Ok(Default::default()),
                    target: Ok(Default::default()),
                }
            }
        }

        impl R2SlurperCreateJobRequest {
            pub fn overwrite<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.overwrite = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for overwrite: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperSourceJobSchema>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
            pub fn target<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperR2TargetSchema>>,
                T::Error: ::std::fmt::Display,
            {
                self.target = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperCreateJobRequest> for super::R2SlurperCreateJobRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperCreateJobRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    overwrite: value.overwrite?,
                    source: value.source?,
                    target: value.target?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperCreateJobRequest> for R2SlurperCreateJobRequest {
            fn from(value: super::R2SlurperCreateJobRequest) -> Self {
                Self {
                    overwrite: Ok(value.overwrite),
                    source: Ok(value.source),
                    target: Ok(value.target),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2SlurperGcsLikeCredsSchema {
            client_email: ::std::result::Result<::std::string::String, ::std::string::String>,
            private_key: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperGcsLikeCredsSchema {
            fn default() -> Self {
                Self {
                    client_email: Err("no value supplied for client_email".to_string()),
                    private_key: Err("no value supplied for private_key".to_string()),
                }
            }
        }

        impl R2SlurperGcsLikeCredsSchema {
            pub fn client_email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.client_email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for client_email: {e}"));
                self
            }
            pub fn private_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.private_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for private_key: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperGcsLikeCredsSchema> for super::R2SlurperGcsLikeCredsSchema {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperGcsLikeCredsSchema,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    client_email: value.client_email?,
                    private_key: value.private_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperGcsLikeCredsSchema> for R2SlurperGcsLikeCredsSchema {
            fn from(value: super::R2SlurperGcsLikeCredsSchema) -> Self {
                Self {
                    client_email: Ok(value.client_email),
                    private_key: Ok(value.private_key),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2SlurperGcsSourceSchema {
            bucket: ::std::result::Result<::std::string::String, ::std::string::String>,
            keys: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            path_prefix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            secret:
                ::std::result::Result<super::R2SlurperGcsLikeCredsSchema, ::std::string::String>,
            vendor:
                ::std::result::Result<super::R2SlurperGcsSourceSchemaVendor, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperGcsSourceSchema {
            fn default() -> Self {
                Self {
                    bucket: Err("no value supplied for bucket".to_string()),
                    keys: Ok(Default::default()),
                    path_prefix: Ok(Default::default()),
                    secret: Err("no value supplied for secret".to_string()),
                    vendor: Err("no value supplied for vendor".to_string()),
                }
            }
        }

        impl R2SlurperGcsSourceSchema {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn keys<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.keys = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for keys: {e}"));
                self
            }
            pub fn path_prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_prefix: {e}"));
                self
            }
            pub fn secret<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperGcsLikeCredsSchema>,
                T::Error: ::std::fmt::Display,
            {
                self.secret = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secret: {e}"));
                self
            }
            pub fn vendor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperGcsSourceSchemaVendor>,
                T::Error: ::std::fmt::Display,
            {
                self.vendor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vendor: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperGcsSourceSchema> for super::R2SlurperGcsSourceSchema {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperGcsSourceSchema,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    keys: value.keys?,
                    path_prefix: value.path_prefix?,
                    secret: value.secret?,
                    vendor: value.vendor?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperGcsSourceSchema> for R2SlurperGcsSourceSchema {
            fn from(value: super::R2SlurperGcsSourceSchema) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    keys: Ok(value.keys),
                    path_prefix: Ok(value.path_prefix),
                    secret: Ok(value.secret),
                    vendor: Ok(value.vendor),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SlurperGcsSourceSchemaVendor {
        #[serde(rename = "gcs")]
        Gcs,
    }

    impl ::std::fmt::Display for R2SlurperGcsSourceSchemaVendor {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Gcs => f.write_str("gcs"),
            }
        }
    }

    impl ::std::str::FromStr for R2SlurperGcsSourceSchemaVendor {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "gcs" => Ok(Self::Gcs),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SlurperGcsSourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2SlurperGcsSourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2SlurperGcsSourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperJobLogResponse {
            created_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            job: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            log_type: ::std::result::Result<
                ::std::option::Option<super::R2SlurperJobLogResponseLogType>,
                ::std::string::String,
            >,
            message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            object_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2SlurperJobLogResponse {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    job: Ok(Default::default()),
                    log_type: Ok(Default::default()),
                    message: Ok(Default::default()),
                    object_key: Ok(Default::default()),
                }
            }
        }

        impl R2SlurperJobLogResponse {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn job<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.job = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for job: {e}"));
                self
            }
            pub fn log_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2SlurperJobLogResponseLogType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.log_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for log_type: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
            pub fn object_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.object_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for object_key: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperJobLogResponse> for super::R2SlurperJobLogResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperJobLogResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    job: value.job?,
                    log_type: value.log_type?,
                    message: value.message?,
                    object_key: value.object_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperJobLogResponse> for R2SlurperJobLogResponse {
            fn from(value: super::R2SlurperJobLogResponse) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    job: Ok(value.job),
                    log_type: Ok(value.log_type),
                    message: Ok(value.message),
                    object_key: Ok(value.object_key),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SlurperJobLogResponseLogType {
        #[serde(rename = "migrationStart")]
        MigrationStart,
        #[serde(rename = "migrationComplete")]
        MigrationComplete,
        #[serde(rename = "migrationAbort")]
        MigrationAbort,
        #[serde(rename = "migrationError")]
        MigrationError,
        #[serde(rename = "migrationPause")]
        MigrationPause,
        #[serde(rename = "migrationResume")]
        MigrationResume,
        #[serde(rename = "migrationErrorFailedContinuation")]
        MigrationErrorFailedContinuation,
        #[serde(rename = "importErrorRetryExhaustion")]
        ImportErrorRetryExhaustion,
        #[serde(rename = "importSkippedStorageClass")]
        ImportSkippedStorageClass,
        #[serde(rename = "importSkippedOversized")]
        ImportSkippedOversized,
        #[serde(rename = "importSkippedEmptyObject")]
        ImportSkippedEmptyObject,
        #[serde(rename = "importSkippedUnsupportedContentType")]
        ImportSkippedUnsupportedContentType,
        #[serde(rename = "importSkippedExcludedContentType")]
        ImportSkippedExcludedContentType,
        #[serde(rename = "importSkippedInvalidMedia")]
        ImportSkippedInvalidMedia,
        #[serde(rename = "importSkippedRequiresRetrieval")]
        ImportSkippedRequiresRetrieval,
    }

    impl ::std::fmt::Display for R2SlurperJobLogResponseLogType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::MigrationStart => f.write_str("migrationStart"),
                Self::MigrationComplete => f.write_str("migrationComplete"),
                Self::MigrationAbort => f.write_str("migrationAbort"),
                Self::MigrationError => f.write_str("migrationError"),
                Self::MigrationPause => f.write_str("migrationPause"),
                Self::MigrationResume => f.write_str("migrationResume"),
                Self::MigrationErrorFailedContinuation => {
                    f.write_str("migrationErrorFailedContinuation")
                }
                Self::ImportErrorRetryExhaustion => f.write_str("importErrorRetryExhaustion"),
                Self::ImportSkippedStorageClass => f.write_str("importSkippedStorageClass"),
                Self::ImportSkippedOversized => f.write_str("importSkippedOversized"),
                Self::ImportSkippedEmptyObject => f.write_str("importSkippedEmptyObject"),
                Self::ImportSkippedUnsupportedContentType => {
                    f.write_str("importSkippedUnsupportedContentType")
                }
                Self::ImportSkippedExcludedContentType => {
                    f.write_str("importSkippedExcludedContentType")
                }
                Self::ImportSkippedInvalidMedia => f.write_str("importSkippedInvalidMedia"),
                Self::ImportSkippedRequiresRetrieval => {
                    f.write_str("importSkippedRequiresRetrieval")
                }
            }
        }
    }

    impl ::std::str::FromStr for R2SlurperJobLogResponseLogType {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "migrationStart" => Ok(Self::MigrationStart),
                "migrationComplete" => Ok(Self::MigrationComplete),
                "migrationAbort" => Ok(Self::MigrationAbort),
                "migrationError" => Ok(Self::MigrationError),
                "migrationPause" => Ok(Self::MigrationPause),
                "migrationResume" => Ok(Self::MigrationResume),
                "migrationErrorFailedContinuation" => Ok(Self::MigrationErrorFailedContinuation),
                "importErrorRetryExhaustion" => Ok(Self::ImportErrorRetryExhaustion),
                "importSkippedStorageClass" => Ok(Self::ImportSkippedStorageClass),
                "importSkippedOversized" => Ok(Self::ImportSkippedOversized),
                "importSkippedEmptyObject" => Ok(Self::ImportSkippedEmptyObject),
                "importSkippedUnsupportedContentType" => {
                    Ok(Self::ImportSkippedUnsupportedContentType)
                }
                "importSkippedExcludedContentType" => Ok(Self::ImportSkippedExcludedContentType),
                "importSkippedInvalidMedia" => Ok(Self::ImportSkippedInvalidMedia),
                "importSkippedRequiresRetrieval" => Ok(Self::ImportSkippedRequiresRetrieval),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SlurperJobLogResponseLogType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2SlurperJobLogResponseLogType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2SlurperJobLogResponseLogType {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperJobProgressResponse {
            created_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            failed_objects:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            objects: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            skipped_objects:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            status: ::std::result::Result<
                ::std::option::Option<super::R2SlurperJobStatus>,
                ::std::string::String,
            >,
            transferred_objects:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperJobProgressResponse {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    failed_objects: Ok(Default::default()),
                    id: Ok(Default::default()),
                    objects: Ok(Default::default()),
                    skipped_objects: Ok(Default::default()),
                    status: Ok(Default::default()),
                    transferred_objects: Ok(Default::default()),
                }
            }
        }

        impl R2SlurperJobProgressResponse {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn failed_objects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.failed_objects = value.try_into().map_err(|e| {
                    format!("error converting supplied value for failed_objects: {e}")
                });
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
            pub fn objects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.objects = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for objects: {e}"));
                self
            }
            pub fn skipped_objects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.skipped_objects = value.try_into().map_err(|e| {
                    format!("error converting supplied value for skipped_objects: {e}")
                });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperJobStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn transferred_objects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.transferred_objects = value.try_into().map_err(|e| {
                    format!("error converting supplied value for transferred_objects: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperJobProgressResponse> for super::R2SlurperJobProgressResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperJobProgressResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    failed_objects: value.failed_objects?,
                    id: value.id?,
                    objects: value.objects?,
                    skipped_objects: value.skipped_objects?,
                    status: value.status?,
                    transferred_objects: value.transferred_objects?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperJobProgressResponse> for R2SlurperJobProgressResponse {
            fn from(value: super::R2SlurperJobProgressResponse) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    failed_objects: Ok(value.failed_objects),
                    id: Ok(value.id),
                    objects: Ok(value.objects),
                    skipped_objects: Ok(value.skipped_objects),
                    status: Ok(value.status),
                    transferred_objects: Ok(value.transferred_objects),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2SlurperJobResponse {
            created_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            finished_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            overwrite: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::R2SlurperJobResponseSource>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::R2SlurperJobStatus>,
                ::std::string::String,
            >,
            target: ::std::result::Result<
                ::std::option::Option<super::R2TargetResponseSchema>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2SlurperJobResponse {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    finished_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    overwrite: Ok(Default::default()),
                    source: Ok(Default::default()),
                    status: Ok(Default::default()),
                    target: Ok(Default::default()),
                }
            }
        }

        impl R2SlurperJobResponse {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn finished_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.finished_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for finished_at: {e}"));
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
            pub fn overwrite<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.overwrite = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for overwrite: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2SlurperJobResponseSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperJobStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn target<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2TargetResponseSchema>>,
                T::Error: ::std::fmt::Display,
            {
                self.target = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperJobResponse> for super::R2SlurperJobResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperJobResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    finished_at: value.finished_at?,
                    id: value.id?,
                    overwrite: value.overwrite?,
                    source: value.source?,
                    status: value.status?,
                    target: value.target?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperJobResponse> for R2SlurperJobResponse {
            fn from(value: super::R2SlurperJobResponse) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    finished_at: Ok(value.finished_at),
                    id: Ok(value.id),
                    overwrite: Ok(value.overwrite),
                    source: Ok(value.source),
                    status: Ok(value.status),
                    target: Ok(value.target),
                }
            }
        }

    ///`R2SlurperJobResponseSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "title": "S3SourceResponseSchema",
    ///      "type": "object",
    ///      "properties": {
    ///        "bucket": {
    ///          "type": "string"
    ///        },
    ///        "endpoint": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "keys": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "pathPrefix": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "vendor": {
    ///          "type": "string",
    ///          "enum": [
    ///            "s3"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "GCSSourceResponseSchema",
    ///      "type": "object",
    ///      "properties": {
    ///        "bucket": {
    ///          "type": "string"
    ///        },
    ///        "keys": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "pathPrefix": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "vendor": {
    ///          "type": "string",
    ///          "enum": [
    ///            "gcs"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "R2SourceResponseSchema",
    ///      "type": "object",
    ///      "properties": {
    ///        "bucket": {
    ///          "type": "string"
    ///        },
    ///        "jurisdiction": {
    ///          "$ref": "#/components/schemas/r2-slurper_Jurisdiction"
    ///        },
    ///        "keys": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "pathPrefix": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "vendor": {
    ///          "type": "string",
    ///          "enum": [
    ///            "r2"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum R2SlurperJobResponseSource {
        S3SourceResponseSchema {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            bucket: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            endpoint: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            keys: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
            #[serde(
                rename = "pathPrefix",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            path_prefix: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            vendor: ::std::option::Option<S3SourceResponseSchemaVendor>,
        },
        GcsSourceResponseSchema {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            bucket: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            keys: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
            #[serde(
                rename = "pathPrefix",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            path_prefix: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            vendor: ::std::option::Option<GcsSourceResponseSchemaVendor>,
        },
        R2SourceResponseSchema {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            bucket: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            jurisdiction: ::std::option::Option<R2SlurperJurisdiction>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            keys: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
            #[serde(
                rename = "pathPrefix",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            path_prefix: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            vendor: ::std::option::Option<R2SourceResponseSchemaVendor>,
        },
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperR2SourceSchema {
            bucket: ::std::result::Result<::std::string::String, ::std::string::String>,
            jurisdiction: ::std::result::Result<
                ::std::option::Option<super::R2SlurperJurisdiction>,
                ::std::string::String,
            >,
            keys: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            path_prefix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            secret: ::std::result::Result<super::R2SlurperS3LikeCredsSchema, ::std::string::String>,
            vendor:
                ::std::result::Result<super::R2SlurperR2SourceSchemaVendor, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperR2SourceSchema {
            fn default() -> Self {
                Self {
                    bucket: Err("no value supplied for bucket".to_string()),
                    jurisdiction: Ok(Default::default()),
                    keys: Ok(Default::default()),
                    path_prefix: Ok(Default::default()),
                    secret: Err("no value supplied for secret".to_string()),
                    vendor: Err("no value supplied for vendor".to_string()),
                }
            }
        }

        impl R2SlurperR2SourceSchema {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn jurisdiction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperJurisdiction>>,
                T::Error: ::std::fmt::Display,
            {
                self.jurisdiction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for jurisdiction: {e}"));
                self
            }
            pub fn keys<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.keys = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for keys: {e}"));
                self
            }
            pub fn path_prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_prefix: {e}"));
                self
            }
            pub fn secret<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperS3LikeCredsSchema>,
                T::Error: ::std::fmt::Display,
            {
                self.secret = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secret: {e}"));
                self
            }
            pub fn vendor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperR2SourceSchemaVendor>,
                T::Error: ::std::fmt::Display,
            {
                self.vendor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vendor: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperR2SourceSchema> for super::R2SlurperR2SourceSchema {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperR2SourceSchema,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    jurisdiction: value.jurisdiction?,
                    keys: value.keys?,
                    path_prefix: value.path_prefix?,
                    secret: value.secret?,
                    vendor: value.vendor?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperR2SourceSchema> for R2SlurperR2SourceSchema {
            fn from(value: super::R2SlurperR2SourceSchema) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    jurisdiction: Ok(value.jurisdiction),
                    keys: Ok(value.keys),
                    path_prefix: Ok(value.path_prefix),
                    secret: Ok(value.secret),
                    vendor: Ok(value.vendor),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SlurperR2SourceSchemaVendor {
        #[serde(rename = "r2")]
        R2,
    }

    impl ::std::fmt::Display for R2SlurperR2SourceSchemaVendor {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::R2 => f.write_str("r2"),
            }
        }
    }

    impl ::std::str::FromStr for R2SlurperR2SourceSchemaVendor {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "r2" => Ok(Self::R2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SlurperR2SourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2SlurperR2SourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2SlurperR2SourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperR2TargetSchema {
            bucket: ::std::result::Result<::std::string::String, ::std::string::String>,
            jurisdiction: ::std::result::Result<
                ::std::option::Option<super::R2SlurperJurisdiction>,
                ::std::string::String,
            >,
            secret: ::std::result::Result<super::R2SlurperS3LikeCredsSchema, ::std::string::String>,
            vendor:
                ::std::result::Result<super::R2SlurperR2TargetSchemaVendor, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperR2TargetSchema {
            fn default() -> Self {
                Self {
                    bucket: Err("no value supplied for bucket".to_string()),
                    jurisdiction: Ok(Default::default()),
                    secret: Err("no value supplied for secret".to_string()),
                    vendor: Err("no value supplied for vendor".to_string()),
                }
            }
        }

        impl R2SlurperR2TargetSchema {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn jurisdiction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperJurisdiction>>,
                T::Error: ::std::fmt::Display,
            {
                self.jurisdiction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for jurisdiction: {e}"));
                self
            }
            pub fn secret<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperS3LikeCredsSchema>,
                T::Error: ::std::fmt::Display,
            {
                self.secret = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secret: {e}"));
                self
            }
            pub fn vendor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperR2TargetSchemaVendor>,
                T::Error: ::std::fmt::Display,
            {
                self.vendor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vendor: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperR2TargetSchema> for super::R2SlurperR2TargetSchema {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperR2TargetSchema,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    jurisdiction: value.jurisdiction?,
                    secret: value.secret?,
                    vendor: value.vendor?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperR2TargetSchema> for R2SlurperR2TargetSchema {
            fn from(value: super::R2SlurperR2TargetSchema) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    jurisdiction: Ok(value.jurisdiction),
                    secret: Ok(value.secret),
                    vendor: Ok(value.vendor),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SlurperR2TargetSchemaVendor {
        #[serde(rename = "r2")]
        R2,
    }

    impl ::std::fmt::Display for R2SlurperR2TargetSchemaVendor {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::R2 => f.write_str("r2"),
            }
        }
    }

    impl ::std::str::FromStr for R2SlurperR2TargetSchemaVendor {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "r2" => Ok(Self::R2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SlurperR2TargetSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2SlurperR2TargetSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2SlurperR2TargetSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2SlurperS3LikeCredsSchema {
            access_key_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            secret_access_key: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperS3LikeCredsSchema {
            fn default() -> Self {
                Self {
                    access_key_id: Err("no value supplied for access_key_id".to_string()),
                    secret_access_key: Err("no value supplied for secret_access_key".to_string()),
                }
            }
        }

        impl R2SlurperS3LikeCredsSchema {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperS3LikeCredsSchema> for super::R2SlurperS3LikeCredsSchema {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperS3LikeCredsSchema,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    secret_access_key: value.secret_access_key?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperS3LikeCredsSchema> for R2SlurperS3LikeCredsSchema {
            fn from(value: super::R2SlurperS3LikeCredsSchema) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    secret_access_key: Ok(value.secret_access_key),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2SlurperS3SourceSchema {
            bucket: ::std::result::Result<::std::string::String, ::std::string::String>,
            endpoint: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            keys: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            path_prefix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            region: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            secret: ::std::result::Result<super::R2SlurperS3LikeCredsSchema, ::std::string::String>,
            vendor:
                ::std::result::Result<super::R2SlurperS3SourceSchemaVendor, ::std::string::String>,
        }

        impl ::std::default::Default for R2SlurperS3SourceSchema {
            fn default() -> Self {
                Self {
                    bucket: Err("no value supplied for bucket".to_string()),
                    endpoint: Ok(Default::default()),
                    keys: Ok(Default::default()),
                    path_prefix: Ok(Default::default()),
                    region: Ok(Default::default()),
                    secret: Err("no value supplied for secret".to_string()),
                    vendor: Err("no value supplied for vendor".to_string()),
                }
            }
        }

        impl R2SlurperS3SourceSchema {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn endpoint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.endpoint = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for endpoint: {e}"));
                self
            }
            pub fn keys<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.keys = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for keys: {e}"));
                self
            }
            pub fn path_prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_prefix: {e}"));
                self
            }
            pub fn region<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.region = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for region: {e}"));
                self
            }
            pub fn secret<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperS3LikeCredsSchema>,
                T::Error: ::std::fmt::Display,
            {
                self.secret = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secret: {e}"));
                self
            }
            pub fn vendor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2SlurperS3SourceSchemaVendor>,
                T::Error: ::std::fmt::Display,
            {
                self.vendor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vendor: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2SlurperS3SourceSchema> for super::R2SlurperS3SourceSchema {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2SlurperS3SourceSchema,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    endpoint: value.endpoint?,
                    keys: value.keys?,
                    path_prefix: value.path_prefix?,
                    region: value.region?,
                    secret: value.secret?,
                    vendor: value.vendor?,
                })
            }
        }

        impl ::std::convert::From<super::R2SlurperS3SourceSchema> for R2SlurperS3SourceSchema {
            fn from(value: super::R2SlurperS3SourceSchema) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    endpoint: Ok(value.endpoint),
                    keys: Ok(value.keys),
                    path_prefix: Ok(value.path_prefix),
                    region: Ok(value.region),
                    secret: Ok(value.secret),
                    vendor: Ok(value.vendor),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2SlurperS3SourceSchemaVendor {
        #[serde(rename = "s3")]
        S3,
    }

    impl ::std::fmt::Display for R2SlurperS3SourceSchemaVendor {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::S3 => f.write_str("s3"),
            }
        }
    }

    impl ::std::str::FromStr for R2SlurperS3SourceSchemaVendor {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "s3" => Ok(Self::S3),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2SlurperS3SourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2SlurperS3SourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2SlurperS3SourceSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`R2SlurperSourceJobSchema`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/r2-slurper_S3SourceSchema"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2-slurper_GCSSourceSchema"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/r2-slurper_R2SourceSchema"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum R2SlurperSourceJobSchema {
        S3SourceSchema(R2SlurperS3SourceSchema),
        GcsSourceSchema(R2SlurperGcsSourceSchema),
        R2SourceSchema(R2SlurperR2SourceSchema),
    }

    impl ::std::convert::From<R2SlurperS3SourceSchema> for R2SlurperSourceJobSchema {
        fn from(value: R2SlurperS3SourceSchema) -> Self {
            Self::S3SourceSchema(value)
        }
    }

    impl ::std::convert::From<R2SlurperGcsSourceSchema> for R2SlurperSourceJobSchema {
        fn from(value: R2SlurperGcsSourceSchema) -> Self {
            Self::GcsSourceSchema(value)
        }
    }

    impl ::std::convert::From<R2SlurperR2SourceSchema> for R2SlurperSourceJobSchema {
        fn from(value: R2SlurperR2SourceSchema) -> Self {
            Self::R2SourceSchema(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2TargetResponseSchema {
            bucket: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            jurisdiction: ::std::result::Result<
                ::std::option::Option<super::R2SlurperJurisdiction>,
                ::std::string::String,
            >,
            vendor: ::std::result::Result<
                ::std::option::Option<super::R2TargetResponseSchemaVendor>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2TargetResponseSchema {
            fn default() -> Self {
                Self {
                    bucket: Ok(Default::default()),
                    jurisdiction: Ok(Default::default()),
                    vendor: Ok(Default::default()),
                }
            }
        }

        impl R2TargetResponseSchema {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn jurisdiction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2SlurperJurisdiction>>,
                T::Error: ::std::fmt::Display,
            {
                self.jurisdiction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for jurisdiction: {e}"));
                self
            }
            pub fn vendor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::R2TargetResponseSchemaVendor>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.vendor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vendor: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2TargetResponseSchema> for super::R2TargetResponseSchema {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2TargetResponseSchema,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    jurisdiction: value.jurisdiction?,
                    vendor: value.vendor?,
                })
            }
        }

        impl ::std::convert::From<super::R2TargetResponseSchema> for R2TargetResponseSchema {
            fn from(value: super::R2TargetResponseSchema) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    jurisdiction: Ok(value.jurisdiction),
                    vendor: Ok(value.vendor),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2TargetResponseSchemaVendor {
        #[serde(rename = "r2")]
        R2,
    }

    impl ::std::fmt::Display for R2TargetResponseSchemaVendor {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::R2 => f.write_str("r2"),
            }
        }
    }

    impl ::std::str::FromStr for R2TargetResponseSchemaVendor {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "r2" => Ok(Self::R2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2TargetResponseSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2TargetResponseSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2TargetResponseSchemaVendor {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2TempAccessCredsRequest {
            bucket: ::std::result::Result<::std::string::String, ::std::string::String>,
            objects: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            parent_access_key_id:
                ::std::result::Result<::std::string::String, ::std::string::String>,
            permission: ::std::result::Result<
                super::R2TempAccessCredsRequestPermission,
                ::std::string::String,
            >,
            prefixes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            ttl_seconds: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for R2TempAccessCredsRequest {
            fn default() -> Self {
                Self {
                    bucket: Err("no value supplied for bucket".to_string()),
                    objects: Ok(Default::default()),
                    parent_access_key_id: Err(
                        "no value supplied for parent_access_key_id".to_string()
                    ),
                    permission: Err("no value supplied for permission".to_string()),
                    prefixes: Ok(Default::default()),
                    ttl_seconds: Err("no value supplied for ttl_seconds".to_string()),
                }
            }
        }

        impl R2TempAccessCredsRequest {
            pub fn bucket<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.bucket = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bucket: {e}"));
                self
            }
            pub fn objects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.objects = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for objects: {e}"));
                self
            }
            pub fn parent_access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.parent_access_key_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for parent_access_key_id: {e}")
                });
                self
            }
            pub fn permission<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2TempAccessCredsRequestPermission>,
                T::Error: ::std::fmt::Display,
            {
                self.permission = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for permission: {e}"));
                self
            }
            pub fn prefixes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.prefixes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefixes: {e}"));
                self
            }
            pub fn ttl_seconds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.ttl_seconds = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ttl_seconds: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2TempAccessCredsRequest> for super::R2TempAccessCredsRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2TempAccessCredsRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bucket: value.bucket?,
                    objects: value.objects?,
                    parent_access_key_id: value.parent_access_key_id?,
                    permission: value.permission?,
                    prefixes: value.prefixes?,
                    ttl_seconds: value.ttl_seconds?,
                })
            }
        }

        impl ::std::convert::From<super::R2TempAccessCredsRequest> for R2TempAccessCredsRequest {
            fn from(value: super::R2TempAccessCredsRequest) -> Self {
                Self {
                    bucket: Ok(value.bucket),
                    objects: Ok(value.objects),
                    parent_access_key_id: Ok(value.parent_access_key_id),
                    permission: Ok(value.permission),
                    prefixes: Ok(value.prefixes),
                    ttl_seconds: Ok(value.ttl_seconds),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum R2TempAccessCredsRequestPermission {
        #[serde(rename = "admin-read-write")]
        AdminReadWrite,
        #[serde(rename = "admin-read-only")]
        AdminReadOnly,
        #[serde(rename = "object-read-write")]
        ObjectReadWrite,
        #[serde(rename = "object-read-only")]
        ObjectReadOnly,
    }

    impl ::std::fmt::Display for R2TempAccessCredsRequestPermission {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AdminReadWrite => f.write_str("admin-read-write"),
                Self::AdminReadOnly => f.write_str("admin-read-only"),
                Self::ObjectReadWrite => f.write_str("object-read-write"),
                Self::ObjectReadOnly => f.write_str("object-read-only"),
            }
        }
    }

    impl ::std::str::FromStr for R2TempAccessCredsRequestPermission {
        type Err = crate::r2::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            match value {
                "admin-read-write" => Ok(Self::AdminReadWrite),
                "admin-read-only" => Ok(Self::AdminReadOnly),
                "object-read-write" => Ok(Self::ObjectReadWrite),
                "object-read-only" => Ok(Self::ObjectReadOnly),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for R2TempAccessCredsRequestPermission {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for R2TempAccessCredsRequestPermission {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for R2TempAccessCredsRequestPermission {
        type Error = crate::r2::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::r2::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct R2TempAccessCredsResponse {
            access_key_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            secret_access_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            session_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for R2TempAccessCredsResponse {
            fn default() -> Self {
                Self {
                    access_key_id: Ok(Default::default()),
                    secret_access_key: Ok(Default::default()),
                    session_token: Ok(Default::default()),
                }
            }
        }

        impl R2TempAccessCredsResponse {
            pub fn access_key_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.access_key_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access_key_id: {e}"));
                self
            }
            pub fn secret_access_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret_access_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secret_access_key: {e}")
                });
                self
            }
            pub fn session_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.session_token = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for session_token: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<R2TempAccessCredsResponse> for super::R2TempAccessCredsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2TempAccessCredsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access_key_id: value.access_key_id?,
                    secret_access_key: value.secret_access_key?,
                    session_token: value.session_token?,
                })
            }
        }

        impl ::std::convert::From<super::R2TempAccessCredsResponse> for R2TempAccessCredsResponse {
            fn from(value: super::R2TempAccessCredsResponse) -> Self {
                Self {
                    access_key_id: Ok(value.access_key_id),
                    secret_access_key: Ok(value.secret_access_key),
                    session_token: Ok(value.session_token),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2V4Response {
            errors: ::std::result::Result<super::R2Errors, ::std::string::String>,
            messages: ::std::result::Result<super::R2Messages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for R2V4Response {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl R2V4Response {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2Errors>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2Messages>,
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

        impl ::std::convert::TryFrom<R2V4Response> for super::R2V4Response {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2V4Response,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::R2V4Response> for R2V4Response {
            fn from(value: super::R2V4Response) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2V4ResponseFailure {
            errors: ::std::result::Result<super::R2Errors, ::std::string::String>,
            messages: ::std::result::Result<super::R2Messages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for R2V4ResponseFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl R2V4ResponseFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2Errors>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2Messages>,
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

        impl ::std::convert::TryFrom<R2V4ResponseFailure> for super::R2V4ResponseFailure {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2V4ResponseFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::R2V4ResponseFailure> for R2V4ResponseFailure {
            fn from(value: super::R2V4ResponseFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct R2V4ResponseList {
            errors: ::std::result::Result<super::R2Errors, ::std::string::String>,
            messages: ::std::result::Result<super::R2Messages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::R2ResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for R2V4ResponseList {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl R2V4ResponseList {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2Errors>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::R2Messages>,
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
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::R2ResultInfo>>,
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

        impl ::std::convert::TryFrom<R2V4ResponseList> for super::R2V4ResponseList {
            type Error = super::error::ConversionError;
            fn try_from(
                value: R2V4ResponseList,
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

        impl ::std::convert::From<super::R2V4ResponseList> for R2V4ResponseList {
            fn from(value: super::R2V4ResponseList) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }
