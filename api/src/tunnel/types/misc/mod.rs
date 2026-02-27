use crate::tunnel::types::*;

    ///Cloudflare account ID
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Cloudflare account ID",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "699d98642c564d2e855e9661899b7252"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct TunnelAccountId(::std::string::String);

    impl ::std::ops::Deref for TunnelAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelAccountId> for ::std::string::String {
        fn from(value: TunnelAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for TunnelAccountId {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelAccountId {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelAccountId {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelAccountId {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for TunnelAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::tunnel::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelApiResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result:
                ::std::result::Result<::std::vec::Vec<::serde_json::Value>, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelApiResponseCollection {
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

        impl TunnelApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::serde_json::Value>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelApiResponseCollection> for super::TunnelApiResponseCollection {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelApiResponseCollection,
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

        impl ::std::convert::From<super::TunnelApiResponseCollection> for TunnelApiResponseCollection {
            fn from(value: super::TunnelApiResponseCollection) -> Self {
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
        pub struct TunnelApiResponseCommon {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result:
                ::std::result::Result<super::TunnelApiResponseCommonResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelApiResponseCommonResult>,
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

        impl ::std::convert::TryFrom<TunnelApiResponseCommon> for super::TunnelApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelApiResponseCommon> for TunnelApiResponseCommon {
            fn from(value: super::TunnelApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::TunnelApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::TunnelApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::TunnelMessages>,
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

        impl ::std::convert::TryFrom<TunnelApiResponseCommonFailure>
            for super::TunnelApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelApiResponseCommonFailure>
            for TunnelApiResponseCommonFailure
        {
            fn from(value: super::TunnelApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl TunnelApiResponseCommonFailureErrorsItem {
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

        impl ::std::convert::TryFrom<TunnelApiResponseCommonFailureErrorsItem>
            for super::TunnelApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelApiResponseCommonFailureErrorsItem>
            for TunnelApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::TunnelApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///`TunnelApiResponseCommonResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {}
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum TunnelApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Value>),
        String(::std::string::String),
    }

    impl ::std::convert::From<::std::vec::Vec<::serde_json::Value>> for TunnelApiResponseCommonResult {
        fn from(value: ::std::vec::Vec<::serde_json::Value>) -> Self {
            Self::Array(value)
        }
    }

    ///`TunnelApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/tunnel_api-response-common"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelApiResponseSingle(pub TunnelApiResponseCommon);

    impl ::std::ops::Deref for TunnelApiResponseSingle {
        type Target = TunnelApiResponseCommon;
        fn deref(&self) -> &TunnelApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelApiResponseSingle> for TunnelApiResponseCommon {
        fn from(value: TunnelApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<TunnelApiResponseCommon> for TunnelApiResponseSingle {
        fn from(value: TunnelApiResponseCommon) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelArgoTunnel {
            connections: ::std::result::Result<
                ::std::vec::Vec<super::TunnelConnection>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<super::TunnelCreatedAt, ::std::string::String>,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::TunnelTunnelId, ::std::string::String>,
            name: ::std::result::Result<super::TunnelTunnelName, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelArgoTunnel {
            fn default() -> Self {
                Self {
                    connections: Err("no value supplied for connections".to_string()),
                    created_at: Err("no value supplied for created_at".to_string()),
                    deleted_at: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl TunnelArgoTunnel {
            pub fn connections<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelConnection>>,
                T::Error: ::std::fmt::Display,
            {
                self.connections = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connections: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelCreatedAt>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelTunnelId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelTunnelName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelArgoTunnel> for super::TunnelArgoTunnel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelArgoTunnel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connections: value.connections?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelArgoTunnel> for TunnelArgoTunnel {
            fn from(value: super::TunnelArgoTunnel) -> Self {
                Self {
                    connections: Ok(value.connections),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelCfdTunnel {
            account_tag: ::std::result::Result<
                ::std::option::Option<super::TunnelAccountId>,
                ::std::string::String,
            >,
            config_src: ::std::result::Result<
                ::std::option::Option<super::TunnelConfigSrc>,
                ::std::string::String,
            >,
            connections: ::std::result::Result<
                ::std::option::Option<super::TunnelConnectionsDeprecated>,
                ::std::string::String,
            >,
            conns_active_at: ::std::result::Result<
                ::std::option::Option<super::TunnelConnsActiveAt>,
                ::std::string::String,
            >,
            conns_inactive_at: ::std::result::Result<
                ::std::option::Option<super::TunnelConnsInactiveAt>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelId>,
                ::std::string::String,
            >,
            metadata: ::std::result::Result<
                ::std::option::Option<super::TunnelMetadata>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelName>,
                ::std::string::String,
            >,
            remote_config: ::std::result::Result<
                ::std::option::Option<super::TunnelRemoteConfig>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::TunnelStatus>,
                ::std::string::String,
            >,
            tun_type: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelCfdTunnel {
            fn default() -> Self {
                Self {
                    account_tag: Ok(Default::default()),
                    config_src: Ok(Default::default()),
                    connections: Ok(Default::default()),
                    conns_active_at: Ok(Default::default()),
                    conns_inactive_at: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    metadata: Ok(Default::default()),
                    name: Ok(Default::default()),
                    remote_config: Ok(Default::default()),
                    status: Ok(Default::default()),
                    tun_type: Ok(Default::default()),
                }
            }
        }

        impl TunnelCfdTunnel {
            pub fn account_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelAccountId>>,
                T::Error: ::std::fmt::Display,
            {
                self.account_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_tag: {e}"));
                self
            }
            pub fn config_src<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConfigSrc>>,
                T::Error: ::std::fmt::Display,
            {
                self.config_src = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config_src: {e}"));
                self
            }
            pub fn connections<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelConnectionsDeprecated>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.connections = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connections: {e}"));
                self
            }
            pub fn conns_active_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnsActiveAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.conns_active_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for conns_active_at: {e}")
                });
                self
            }
            pub fn conns_inactive_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnsInactiveAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.conns_inactive_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for conns_inactive_at: {e}")
                });
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelMetadata>>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn remote_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRemoteConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.remote_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for remote_config: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn tun_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelType>>,
                T::Error: ::std::fmt::Display,
            {
                self.tun_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tun_type: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelCfdTunnel> for super::TunnelCfdTunnel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelCfdTunnel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_tag: value.account_tag?,
                    config_src: value.config_src?,
                    connections: value.connections?,
                    conns_active_at: value.conns_active_at?,
                    conns_inactive_at: value.conns_inactive_at?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    metadata: value.metadata?,
                    name: value.name?,
                    remote_config: value.remote_config?,
                    status: value.status?,
                    tun_type: value.tun_type?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelCfdTunnel> for TunnelCfdTunnel {
            fn from(value: super::TunnelCfdTunnel) -> Self {
                Self {
                    account_tag: Ok(value.account_tag),
                    config_src: Ok(value.config_src),
                    connections: Ok(value.connections),
                    conns_active_at: Ok(value.conns_active_at),
                    conns_inactive_at: Ok(value.conns_inactive_at),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    metadata: Ok(value.metadata),
                    name: Ok(value.name),
                    remote_config: Ok(value.remote_config),
                    status: Ok(value.status),
                    tun_type: Ok(value.tun_type),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelCfdTunnelResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelCfdTunnel>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelCfdTunnelResponseCollection {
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

        impl TunnelCfdTunnelResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelCfdTunnel>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelCfdTunnelResponseCollection>
            for super::TunnelCfdTunnelResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelCfdTunnelResponseCollection,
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

        impl ::std::convert::From<super::TunnelCfdTunnelResponseCollection>
            for TunnelCfdTunnelResponseCollection
        {
            fn from(value: super::TunnelCfdTunnelResponseCollection) -> Self {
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
        pub struct TunnelCfdTunnelResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelCfdTunnel, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelCfdTunnelResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelCfdTunnelResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelCfdTunnel>,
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

        impl ::std::convert::TryFrom<TunnelCfdTunnelResponseSingle>
            for super::TunnelCfdTunnelResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelCfdTunnelResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelCfdTunnelResponseSingle> for TunnelCfdTunnelResponseSingle {
            fn from(value: super::TunnelCfdTunnelResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///UUID of the Cloudflare Tunnel connector.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the Cloudflare Tunnel connector.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "1bedc50d-42b3-473c-b108-ff3d10c0d925"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelClientId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelClientId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelClientId> for ::uuid::Uuid {
        fn from(value: TunnelClientId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelClientId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelClientId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelClientId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelClientId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelClientId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///UUID of the tunnel.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the tunnel.",
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelComponentsSchemasTunnelId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelComponentsSchemasTunnelId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelComponentsSchemasTunnelId> for ::uuid::Uuid {
        fn from(value: TunnelComponentsSchemasTunnelId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelComponentsSchemasTunnelId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelComponentsSchemasTunnelId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelComponentsSchemasTunnelId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelComponentsSchemasTunnelId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelComponentsSchemasTunnelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelConfig {
            ingress: ::std::result::Result<
                ::std::vec::Vec<super::TunnelIngressRule>,
                ::std::string::String,
            >,
            origin_request: ::std::result::Result<
                ::std::option::Option<super::TunnelOriginRequest>,
                ::std::string::String,
            >,
            warp_routing: ::std::result::Result<
                ::std::option::Option<super::TunnelConfigWarpRouting>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelConfig {
            fn default() -> Self {
                Self {
                    ingress: Ok(Default::default()),
                    origin_request: Ok(Default::default()),
                    warp_routing: Ok(Default::default()),
                }
            }
        }

        impl TunnelConfig {
            pub fn ingress<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelIngressRule>>,
                T::Error: ::std::fmt::Display,
            {
                self.ingress = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ingress: {e}"));
                self
            }
            pub fn origin_request<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelOriginRequest>>,
                T::Error: ::std::fmt::Display,
            {
                self.origin_request = value.try_into().map_err(|e| {
                    format!("error converting supplied value for origin_request: {e}")
                });
                self
            }
            pub fn warp_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConfigWarpRouting>>,
                T::Error: ::std::fmt::Display,
            {
                self.warp_routing = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for warp_routing: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelConfig> for super::TunnelConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ingress: value.ingress?,
                    origin_request: value.origin_request?,
                    warp_routing: value.warp_routing?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelConfig> for TunnelConfig {
            fn from(value: super::TunnelConfig) -> Self {
                Self {
                    ingress: Ok(value.ingress),
                    origin_request: Ok(value.origin_request),
                    warp_routing: Ok(value.warp_routing),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum TunnelConfigSrc {
        #[serde(rename = "local")]
        Local,
        #[serde(rename = "cloudflare")]
        Cloudflare,
    }

    impl ::std::fmt::Display for TunnelConfigSrc {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Local => f.write_str("local"),
                Self::Cloudflare => f.write_str("cloudflare"),
            }
        }
    }

    impl ::std::str::FromStr for TunnelConfigSrc {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            match value {
                "local" => Ok(Self::Local),
                "cloudflare" => Ok(Self::Cloudflare),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelConfigSrc {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelConfigSrc {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelConfigSrc {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The version of the remote tunnel configuration. Used internally to sync
    /// cloudflared with the Zero Trust dashboard.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The version of the remote tunnel configuration. Used
    /// internally to sync cloudflared with the Zero Trust dashboard.",
    ///  "type": "integer"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelConfigVersion(pub i64);

    impl ::std::ops::Deref for TunnelConfigVersion {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelConfigVersion> for i64 {
        fn from(value: TunnelConfigVersion) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for TunnelConfigVersion {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelConfigVersion {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelConfigVersion {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelConfigVersion {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelConfigVersion {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelConfigWarpRouting {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelConfigWarpRouting {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl TunnelConfigWarpRouting {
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

        impl ::std::convert::TryFrom<TunnelConfigWarpRouting> for super::TunnelConfigWarpRouting {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelConfigWarpRouting,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelConfigWarpRouting> for TunnelConfigWarpRouting {
            fn from(value: super::TunnelConfigWarpRouting) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelConfiguration {
            account_id: ::std::result::Result<
                ::std::option::Option<super::TunnelIdentifier>,
                ::std::string::String,
            >,
            config: ::std::result::Result<
                ::std::option::Option<super::TunnelConfig>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelTimestamp>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::TunnelSchemasConfigSrc>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelSchemasTunnelId>,
                ::std::string::String,
            >,
            version: ::std::result::Result<
                ::std::option::Option<super::TunnelSchemasConfigVersion>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelConfiguration {
            fn default() -> Self {
                Self {
                    account_id: Ok(Default::default()),
                    config: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    source: Ok(Default::default()),
                    tunnel_id: Ok(Default::default()),
                    version: Ok(Default::default()),
                }
            }
        }

        impl TunnelConfiguration {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSchemasConfigSrc>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSchemasTunnelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelSchemasConfigVersion>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for version: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelConfiguration> for super::TunnelConfiguration {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelConfiguration,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                    config: value.config?,
                    created_at: value.created_at?,
                    source: value.source?,
                    tunnel_id: value.tunnel_id?,
                    version: value.version?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelConfiguration> for TunnelConfiguration {
            fn from(value: super::TunnelConfiguration) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                    config: Ok(value.config),
                    created_at: Ok(value.created_at),
                    source: Ok(value.source),
                    tunnel_id: Ok(value.tunnel_id),
                    version: Ok(value.version),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelConfigurationResponse {
            errors: ::std::result::Result<super::TunnelSchemasMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelSchemasMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::TunnelConfiguration>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelConfigurationResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelConfigurationResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConfiguration>>,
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

        impl ::std::convert::TryFrom<TunnelConfigurationResponse> for super::TunnelConfigurationResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelConfigurationResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelConfigurationResponse> for TunnelConfigurationResponse {
            fn from(value: super::TunnelConfigurationResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelConnection {
            colo_name: ::std::result::Result<
                ::std::option::Option<super::TunnelColoName>,
                ::std::string::String,
            >,
            is_pending_reconnect: ::std::result::Result<
                ::std::option::Option<super::TunnelIsPendingReconnect>,
                ::std::string::String,
            >,
            uuid: ::std::result::Result<
                ::std::option::Option<super::TunnelConnectionId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelConnection {
            fn default() -> Self {
                Self {
                    colo_name: Ok(Default::default()),
                    is_pending_reconnect: Ok(Default::default()),
                    uuid: Ok(Default::default()),
                }
            }
        }

        impl TunnelConnection {
            pub fn colo_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelColoName>>,
                T::Error: ::std::fmt::Display,
            {
                self.colo_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for colo_name: {e}"));
                self
            }
            pub fn is_pending_reconnect<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIsPendingReconnect>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_pending_reconnect = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_pending_reconnect: {e}")
                });
                self
            }
            pub fn uuid<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnectionId>>,
                T::Error: ::std::fmt::Display,
            {
                self.uuid = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for uuid: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelConnection> for super::TunnelConnection {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelConnection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    colo_name: value.colo_name?,
                    is_pending_reconnect: value.is_pending_reconnect?,
                    uuid: value.uuid?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelConnection> for TunnelConnection {
            fn from(value: super::TunnelConnection) -> Self {
                Self {
                    colo_name: Ok(value.colo_name),
                    is_pending_reconnect: Ok(value.is_pending_reconnect),
                    uuid: Ok(value.uuid),
                }
            }
        }

    ///UUID of the Cloudflare Tunnel connection.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the Cloudflare Tunnel connection.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "1bedc50d-42b3-473c-b108-ff3d10c0d925"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelConnectionId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelConnectionId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelConnectionId> for ::uuid::Uuid {
        fn from(value: TunnelConnectionId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelConnectionId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelConnectionId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelConnectionId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelConnectionId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelConnectionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The Cloudflare Tunnel connections between your origin and Cloudflare's
    /// edge.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The Cloudflare Tunnel connections between your origin
    /// and Cloudflare's edge.",
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/tunnel_schemas-connection"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelConnections(pub ::std::vec::Vec<TunnelSchemasConnection>);

    impl ::std::ops::Deref for TunnelConnections {
        type Target = ::std::vec::Vec<TunnelSchemasConnection>;
        fn deref(&self) -> &::std::vec::Vec<TunnelSchemasConnection> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelConnections> for ::std::vec::Vec<TunnelSchemasConnection> {
        fn from(value: TunnelConnections) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<TunnelSchemasConnection>> for TunnelConnections {
        fn from(value: ::std::vec::Vec<TunnelSchemasConnection>) -> Self {
            Self(value)
        }
    }

    ///The Cloudflare Tunnel connections between your origin and Cloudflare's
    /// edge.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The Cloudflare Tunnel connections between your origin
    /// and Cloudflare's edge.",
    ///  "deprecated": true,
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/tunnel_schemas-connection"
    ///  },
    ///  "x-stainless-deprecation-message": "This field will start returning an
    /// empty array. To fetch the connections of a given tunnel, please use the
    /// dedicated endpoint
    /// `/accounts/{account_id}/{tunnel_type}/{tunnel_id}/connections`"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelConnectionsDeprecated(pub ::std::vec::Vec<TunnelSchemasConnection>);

    impl ::std::ops::Deref for TunnelConnectionsDeprecated {
        type Target = ::std::vec::Vec<TunnelSchemasConnection>;
        fn deref(&self) -> &::std::vec::Vec<TunnelSchemasConnection> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelConnectionsDeprecated>
        for ::std::vec::Vec<TunnelSchemasConnection>
    {
        fn from(value: TunnelConnectionsDeprecated) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<TunnelSchemasConnection>>
        for TunnelConnectionsDeprecated
    {
        fn from(value: ::std::vec::Vec<TunnelSchemasConnection>) -> Self {
            Self(value)
        }
    }

    ///Timestamp of when the tunnel established at least one connection to
    /// Cloudflare's edge. If `null`, the tunnel is inactive.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Timestamp of when the tunnel established at least one connection to Cloudflare's edge. If `null`, the tunnel is inactive.",
    ///  "examples": [
    ///    "2009-11-10T23:00:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelConnsActiveAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for TunnelConnsActiveAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelConnsActiveAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: TunnelConnsActiveAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for TunnelConnsActiveAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelConnsActiveAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelConnsActiveAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelConnsActiveAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelConnsActiveAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Timestamp of when the tunnel became inactive (no connections to
    /// Cloudflare's edge). If `null`, the tunnel is active.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Timestamp of when the tunnel became inactive (no connections to Cloudflare's edge). If `null`, the tunnel is active.",
    ///  "examples": [
    ///    "2009-11-10T23:00:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelConnsInactiveAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for TunnelConnsInactiveAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelConnsInactiveAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: TunnelConnsInactiveAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for TunnelConnsInactiveAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelConnsInactiveAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelConnsInactiveAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelConnsInactiveAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelConnsInactiveAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Timestamp of when the resource was created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Timestamp of when the resource was created.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2021-01-25T18:22:34.317854Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelCreatedAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for TunnelCreatedAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelCreatedAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: TunnelCreatedAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for TunnelCreatedAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelCreatedAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelCreatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelCreatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelCreatedAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Timestamp of when the resource was deleted. If `null`, the resource has
    /// not been deleted.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Timestamp of when the resource was deleted. If `null`,
    /// the resource has not been deleted.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2009-11-10T23:00:00.000000Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelDeletedAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for TunnelDeletedAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelDeletedAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: TunnelDeletedAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for TunnelDeletedAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelDeletedAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelDeletedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelDeletedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelDeletedAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelEmptyResponse {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelEmptyResponseResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelEmptyResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelEmptyResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelEmptyResponseResult>,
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

        impl ::std::convert::TryFrom<TunnelEmptyResponse> for super::TunnelEmptyResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelEmptyResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelEmptyResponse> for TunnelEmptyResponse {
            fn from(value: super::TunnelEmptyResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`TunnelEmptyResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        null
    ///      ]
    ///    },
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "not": {
    ///        "type": "array",
    ///        "items": {}
    ///      }
    ///    },
    ///    {
    ///      "not": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelEmptyResponseResult(
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    );

    impl ::std::ops::Deref for TunnelEmptyResponseResult {
        type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
        fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelEmptyResponseResult>
        for ::serde_json::Map<::std::string::String, ::serde_json::Value>
    {
        fn from(value: TunnelEmptyResponseResult) -> Self {
            value.0
        }
    }

    impl<'de> ::serde::Deserialize<'de> for TunnelEmptyResponseResult {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<::serde_json::Map<
                ::std::string::String,
                ::serde_json::Value,
            >>::deserialize(deserializer)?)
            .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///Features enabled for the Cloudflare Tunnel.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Features enabled for the Cloudflare Tunnel.",
    ///  "type": "array",
    ///  "items": {
    ///    "examples": [
    ///      "ha-origin"
    ///    ],
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelFeatures(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for TunnelFeatures {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelFeatures> for ::std::vec::Vec<::std::string::String> {
        fn from(value: TunnelFeatures) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for TunnelFeatures {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelHostnameRoute {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelHostnameComment>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            hostname: ::std::result::Result<
                ::std::option::Option<super::TunnelHostname>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelHostnameRouteId>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelComponentsSchemasTunnelId>,
                ::std::string::String,
            >,
            tunnel_name: ::std::result::Result<
                ::std::option::Option<super::TunnelSchemasTunnelName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelHostnameRoute {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    hostname: Ok(Default::default()),
                    id: Ok(Default::default()),
                    tunnel_id: Ok(Default::default()),
                    tunnel_name: Ok(Default::default()),
                }
            }
        }

        impl TunnelHostnameRoute {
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
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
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
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelHostnameRouteId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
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
            pub fn tunnel_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSchemasTunnelName>>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelHostnameRoute> for super::TunnelHostnameRoute {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelHostnameRoute,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    hostname: value.hostname?,
                    id: value.id?,
                    tunnel_id: value.tunnel_id?,
                    tunnel_name: value.tunnel_name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelHostnameRoute> for TunnelHostnameRoute {
            fn from(value: super::TunnelHostnameRoute) -> Self {
                Self {
                    comment: Ok(value.comment),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    hostname: Ok(value.hostname),
                    id: Ok(value.id),
                    tunnel_id: Ok(value.tunnel_id),
                    tunnel_name: Ok(value.tunnel_name),
                }
            }
        }

    ///The hostname route ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The hostname route ID.",
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelHostnameRouteId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelHostnameRouteId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelHostnameRouteId> for ::uuid::Uuid {
        fn from(value: TunnelHostnameRouteId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelHostnameRouteId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelHostnameRouteId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelHostnameRouteId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelHostnameRouteId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelHostnameRouteId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelHostnameRouteResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelHostnameRoute>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelHostnameRouteResponseCollection {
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

        impl TunnelHostnameRouteResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelHostnameRoute>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelHostnameRouteResponseCollection>
            for super::TunnelHostnameRouteResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelHostnameRouteResponseCollection,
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

        impl ::std::convert::From<super::TunnelHostnameRouteResponseCollection>
            for TunnelHostnameRouteResponseCollection
        {
            fn from(value: super::TunnelHostnameRouteResponseCollection) -> Self {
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
        pub struct TunnelHostnameRouteResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelHostnameRoute, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelHostnameRouteResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelHostnameRouteResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelHostnameRoute>,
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

        impl ::std::convert::TryFrom<TunnelHostnameRouteResponseSingle>
            for super::TunnelHostnameRouteResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelHostnameRouteResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelHostnameRouteResponseSingle>
            for TunnelHostnameRouteResponseSingle
        {
            fn from(value: super::TunnelHostnameRouteResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///A flag to enable the ICMP proxy for the account network.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A flag to enable the ICMP proxy for the account
    /// network.",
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
    pub struct TunnelIcmpProxyEnabled(pub bool);

    impl ::std::ops::Deref for TunnelIcmpProxyEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelIcmpProxyEnabled> for bool {
        fn from(value: TunnelIcmpProxyEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for TunnelIcmpProxyEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelIcmpProxyEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelIcmpProxyEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelIcmpProxyEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelIcmpProxyEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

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
    pub struct TunnelIdentifier(::std::string::String);

    impl ::std::ops::Deref for TunnelIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelIdentifier> for ::std::string::String {
        fn from(value: TunnelIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for TunnelIdentifier {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelIdentifier {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelIdentifier {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelIdentifier {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for TunnelIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::tunnel::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelIngressRule {
            hostname: ::std::result::Result<::std::string::String, ::std::string::String>,
            origin_request: ::std::result::Result<
                ::std::option::Option<super::TunnelOriginRequest>,
                ::std::string::String,
            >,
            path: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            service: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelIngressRule {
            fn default() -> Self {
                Self {
                    hostname: Err("no value supplied for hostname".to_string()),
                    origin_request: Ok(Default::default()),
                    path: Ok(Default::default()),
                    service: Err("no value supplied for service".to_string()),
                }
            }
        }

        impl TunnelIngressRule {
            pub fn hostname<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.hostname = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostname: {e}"));
                self
            }
            pub fn origin_request<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelOriginRequest>>,
                T::Error: ::std::fmt::Display,
            {
                self.origin_request = value.try_into().map_err(|e| {
                    format!("error converting supplied value for origin_request: {e}")
                });
                self
            }
            pub fn path<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path: {e}"));
                self
            }
            pub fn service<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.service = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for service: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelIngressRule> for super::TunnelIngressRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelIngressRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    hostname: value.hostname?,
                    origin_request: value.origin_request?,
                    path: value.path?,
                    service: value.service?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelIngressRule> for TunnelIngressRule {
            fn from(value: super::TunnelIngressRule) -> Self {
                Self {
                    hostname: Ok(value.hostname),
                    origin_request: Ok(value.origin_request),
                    path: Ok(value.path),
                    service: Ok(value.service),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelIp(pub ::std::string::String);

    impl ::std::ops::Deref for TunnelIp {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelIp> for ::std::string::String {
        fn from(value: TunnelIp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for TunnelIp {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelIp {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for TunnelIp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If `true`, this virtual network is the default for the account.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If `true`, this virtual network is the default for the
    /// account.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelIsDefaultNetwork(pub bool);

    impl ::std::ops::Deref for TunnelIsDefaultNetwork {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelIsDefaultNetwork> for bool {
        fn from(value: TunnelIsDefaultNetwork) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for TunnelIsDefaultNetwork {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelIsDefaultNetwork {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelIsDefaultNetwork {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelIsDefaultNetwork {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelIsDefaultNetwork {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If `true`, this virtual network is the default for the account.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If `true`, this virtual network is the default for the
    /// account.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelIsDefaultNetworkOptional(pub bool);

    impl ::std::ops::Deref for TunnelIsDefaultNetworkOptional {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelIsDefaultNetworkOptional> for bool {
        fn from(value: TunnelIsDefaultNetworkOptional) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for TunnelIsDefaultNetworkOptional {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelIsDefaultNetworkOptional {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelIsDefaultNetworkOptional {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelIsDefaultNetworkOptional {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelIsDefaultNetworkOptional {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Cloudflare continues to track connections for several minutes after they
    /// disconnect. This is an optimization to improve latency and reliability
    /// of reconnecting.  If `true`, the connection has disconnected but is
    /// still being tracked. If `false`, the connection is actively serving
    /// traffic.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Cloudflare continues to track connections for several
    /// minutes after they disconnect. This is an optimization to improve
    /// latency and reliability of reconnecting.  If `true`, the connection has
    /// disconnected but is still being tracked. If `false`, the connection is
    /// actively serving traffic.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelIsPendingReconnect(pub bool);

    impl ::std::ops::Deref for TunnelIsPendingReconnect {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelIsPendingReconnect> for bool {
        fn from(value: TunnelIsPendingReconnect) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for TunnelIsPendingReconnect {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelIsPendingReconnect {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelIsPendingReconnect {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelIsPendingReconnect {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelIsPendingReconnect {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelLegacyTunnelResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelArgoTunnel>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelLegacyTunnelResponseCollection {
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

        impl TunnelLegacyTunnelResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelArgoTunnel>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelLegacyTunnelResponseCollection>
            for super::TunnelLegacyTunnelResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelLegacyTunnelResponseCollection,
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

        impl ::std::convert::From<super::TunnelLegacyTunnelResponseCollection>
            for TunnelLegacyTunnelResponseCollection
        {
            fn from(value: super::TunnelLegacyTunnelResponseCollection) -> Self {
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
        pub struct TunnelLegacyTunnelResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelArgoTunnel, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelLegacyTunnelResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelLegacyTunnelResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelArgoTunnel>,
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

        impl ::std::convert::TryFrom<TunnelLegacyTunnelResponseSingle>
            for super::TunnelLegacyTunnelResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelLegacyTunnelResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelLegacyTunnelResponseSingle>
            for TunnelLegacyTunnelResponseSingle
        {
            fn from(value: super::TunnelLegacyTunnelResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum TunnelManagementResources {
        #[serde(rename = "logs")]
        Logs,
    }

    impl ::std::fmt::Display for TunnelManagementResources {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Logs => f.write_str("logs"),
            }
        }
    }

    impl ::std::str::FromStr for TunnelManagementResources {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            match value {
                "logs" => Ok(Self::Logs),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelManagementResources {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelManagementResources {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelManagementResources {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`TunnelMessages`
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
    pub struct TunnelMessages(pub ::std::vec::Vec<TunnelMessagesItem>);

    impl ::std::ops::Deref for TunnelMessages {
        type Target = ::std::vec::Vec<TunnelMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<TunnelMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelMessages> for ::std::vec::Vec<TunnelMessagesItem> {
        fn from(value: TunnelMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<TunnelMessagesItem>> for TunnelMessages {
        fn from(value: ::std::vec::Vec<TunnelMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl TunnelMessagesItem {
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

        impl ::std::convert::TryFrom<TunnelMessagesItem> for super::TunnelMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelMessagesItem> for TunnelMessagesItem {
            fn from(value: super::TunnelMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///Metadata associated with the tunnel.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Metadata associated with the tunnel.",
    ///  "examples": [
    ///    {}
    ///  ],
    ///  "type": "object"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelMetadata(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);

    impl ::std::ops::Deref for TunnelMetadata {
        type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
        fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelMetadata>
        for ::serde_json::Map<::std::string::String, ::serde_json::Value>
    {
        fn from(value: TunnelMetadata) -> Self {
            value.0
        }
    }

    ///A flag to enable WARP to WARP traffic.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A flag to enable WARP to WARP traffic.",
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
    pub struct TunnelOfframpWarpEnabled(pub bool);

    impl ::std::ops::Deref for TunnelOfframpWarpEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelOfframpWarpEnabled> for bool {
        fn from(value: TunnelOfframpWarpEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for TunnelOfframpWarpEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelOfframpWarpEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelOfframpWarpEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelOfframpWarpEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelOfframpWarpEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelOriginRequest {
            access: ::std::result::Result<
                ::std::option::Option<super::TunnelOriginRequestAccess>,
                ::std::string::String,
            >,
            ca_pool: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            connect_timeout:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            disable_chunked_encoding:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            http2_origin: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            http_host_header: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            keep_alive_connections:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            keep_alive_timeout:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            match_sn_ito_host:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            no_happy_eyeballs:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            no_tls_verify:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            origin_server_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            proxy_type: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            tcp_keep_alive:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            tls_timeout: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelOriginRequest {
            fn default() -> Self {
                Self {
                    access: Ok(Default::default()),
                    ca_pool: Ok(Default::default()),
                    connect_timeout: Ok(Default::default()),
                    disable_chunked_encoding: Ok(Default::default()),
                    http2_origin: Ok(Default::default()),
                    http_host_header: Ok(Default::default()),
                    keep_alive_connections: Ok(Default::default()),
                    keep_alive_timeout: Ok(Default::default()),
                    match_sn_ito_host: Ok(Default::default()),
                    no_happy_eyeballs: Ok(Default::default()),
                    no_tls_verify: Ok(Default::default()),
                    origin_server_name: Ok(Default::default()),
                    proxy_type: Ok(Default::default()),
                    tcp_keep_alive: Ok(Default::default()),
                    tls_timeout: Ok(Default::default()),
                }
            }
        }

        impl TunnelOriginRequest {
            pub fn access<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelOriginRequestAccess>>,
                T::Error: ::std::fmt::Display,
            {
                self.access = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access: {e}"));
                self
            }
            pub fn ca_pool<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ca_pool = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ca_pool: {e}"));
                self
            }
            pub fn connect_timeout<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.connect_timeout = value.try_into().map_err(|e| {
                    format!("error converting supplied value for connect_timeout: {e}")
                });
                self
            }
            pub fn disable_chunked_encoding<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.disable_chunked_encoding = value.try_into().map_err(|e| {
                    format!("error converting supplied value for disable_chunked_encoding: {e}")
                });
                self
            }
            pub fn http2_origin<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.http2_origin = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for http2_origin: {e}"));
                self
            }
            pub fn http_host_header<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.http_host_header = value.try_into().map_err(|e| {
                    format!("error converting supplied value for http_host_header: {e}")
                });
                self
            }
            pub fn keep_alive_connections<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.keep_alive_connections = value.try_into().map_err(|e| {
                    format!("error converting supplied value for keep_alive_connections: {e}")
                });
                self
            }
            pub fn keep_alive_timeout<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.keep_alive_timeout = value.try_into().map_err(|e| {
                    format!("error converting supplied value for keep_alive_timeout: {e}")
                });
                self
            }
            pub fn match_sn_ito_host<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.match_sn_ito_host = value.try_into().map_err(|e| {
                    format!("error converting supplied value for match_sn_ito_host: {e}")
                });
                self
            }
            pub fn no_happy_eyeballs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.no_happy_eyeballs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for no_happy_eyeballs: {e}")
                });
                self
            }
            pub fn no_tls_verify<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.no_tls_verify = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for no_tls_verify: {e}"));
                self
            }
            pub fn origin_server_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.origin_server_name = value.try_into().map_err(|e| {
                    format!("error converting supplied value for origin_server_name: {e}")
                });
                self
            }
            pub fn proxy_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.proxy_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for proxy_type: {e}"));
                self
            }
            pub fn tcp_keep_alive<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.tcp_keep_alive = value.try_into().map_err(|e| {
                    format!("error converting supplied value for tcp_keep_alive: {e}")
                });
                self
            }
            pub fn tls_timeout<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.tls_timeout = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tls_timeout: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelOriginRequest> for super::TunnelOriginRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelOriginRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access: value.access?,
                    ca_pool: value.ca_pool?,
                    connect_timeout: value.connect_timeout?,
                    disable_chunked_encoding: value.disable_chunked_encoding?,
                    http2_origin: value.http2_origin?,
                    http_host_header: value.http_host_header?,
                    keep_alive_connections: value.keep_alive_connections?,
                    keep_alive_timeout: value.keep_alive_timeout?,
                    match_sn_ito_host: value.match_sn_ito_host?,
                    no_happy_eyeballs: value.no_happy_eyeballs?,
                    no_tls_verify: value.no_tls_verify?,
                    origin_server_name: value.origin_server_name?,
                    proxy_type: value.proxy_type?,
                    tcp_keep_alive: value.tcp_keep_alive?,
                    tls_timeout: value.tls_timeout?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelOriginRequest> for TunnelOriginRequest {
            fn from(value: super::TunnelOriginRequest) -> Self {
                Self {
                    access: Ok(value.access),
                    ca_pool: Ok(value.ca_pool),
                    connect_timeout: Ok(value.connect_timeout),
                    disable_chunked_encoding: Ok(value.disable_chunked_encoding),
                    http2_origin: Ok(value.http2_origin),
                    http_host_header: Ok(value.http_host_header),
                    keep_alive_connections: Ok(value.keep_alive_connections),
                    keep_alive_timeout: Ok(value.keep_alive_timeout),
                    match_sn_ito_host: Ok(value.match_sn_ito_host),
                    no_happy_eyeballs: Ok(value.no_happy_eyeballs),
                    no_tls_verify: Ok(value.no_tls_verify),
                    origin_server_name: Ok(value.origin_server_name),
                    proxy_type: Ok(value.proxy_type),
                    tcp_keep_alive: Ok(value.tcp_keep_alive),
                    tls_timeout: Ok(value.tls_timeout),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelOriginRequestAccess {
            aud_tag: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            required: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            team_name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelOriginRequestAccess {
            fn default() -> Self {
                Self {
                    aud_tag: Err("no value supplied for aud_tag".to_string()),
                    required: Ok(Default::default()),
                    team_name: Err("no value supplied for team_name".to_string()),
                }
            }
        }

        impl TunnelOriginRequestAccess {
            pub fn aud_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.aud_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for aud_tag: {e}"));
                self
            }
            pub fn required<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.required = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for required: {e}"));
                self
            }
            pub fn team_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.team_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for team_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelOriginRequestAccess> for super::TunnelOriginRequestAccess {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelOriginRequestAccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    aud_tag: value.aud_tag?,
                    required: value.required?,
                    team_name: value.team_name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelOriginRequestAccess> for TunnelOriginRequestAccess {
            fn from(value: super::TunnelOriginRequestAccess) -> Self {
                Self {
                    aud_tag: Ok(value.aud_tag),
                    required: Ok(value.required),
                    team_name: Ok(value.team_name),
                }
            }
        }

    ///If `true`, the tunnel can be configured remotely from the Zero Trust
    /// dashboard. If `false`, the tunnel must be configured locally on the
    /// origin machine.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If `true`, the tunnel can be configured remotely from
    /// the Zero Trust dashboard. If `false`, the tunnel must be configured
    /// locally on the origin machine.",
    ///  "deprecated": true,
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-deprecation-message": "Use the config_src field instead.",
    ///  "x-stainless-ignore": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelRemoteConfig(pub bool);

    impl ::std::ops::Deref for TunnelRemoteConfig {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelRemoteConfig> for bool {
        fn from(value: TunnelRemoteConfig) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for TunnelRemoteConfig {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelRemoteConfig {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelRemoteConfig {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelRemoteConfig {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelRemoteConfig {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl TunnelResultInfo {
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

        impl ::std::convert::TryFrom<TunnelResultInfo> for super::TunnelResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelResultInfo> for TunnelResultInfo {
            fn from(value: super::TunnelResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelRoute {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelRouteComment>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelRouteId>,
                ::std::string::String,
            >,
            network: ::std::result::Result<
                ::std::option::Option<super::TunnelIpNetwork>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelId>,
                ::std::string::String,
            >,
            virtual_network_id: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelRoute {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    network: Ok(Default::default()),
                    tunnel_id: Ok(Default::default()),
                    virtual_network_id: Ok(Default::default()),
                }
            }
        }

        impl TunnelRoute {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRouteComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRouteId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIpNetwork>>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
            pub fn virtual_network_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelVirtualNetworkId>>,
                T::Error: ::std::fmt::Display,
            {
                self.virtual_network_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for virtual_network_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelRoute> for super::TunnelRoute {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelRoute,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    network: value.network?,
                    tunnel_id: value.tunnel_id?,
                    virtual_network_id: value.virtual_network_id?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelRoute> for TunnelRoute {
            fn from(value: super::TunnelRoute) -> Self {
                Self {
                    comment: Ok(value.comment),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    network: Ok(value.network),
                    tunnel_id: Ok(value.tunnel_id),
                    virtual_network_id: Ok(value.virtual_network_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelRouteCreateATunnelRouteWithCidrBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelRouteComment>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<super::TunnelTunnelId, ::std::string::String>,
            virtual_network_id: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelRouteCreateATunnelRouteWithCidrBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    tunnel_id: Err("no value supplied for tunnel_id".to_string()),
                    virtual_network_id: Ok(Default::default()),
                }
            }
        }

        impl TunnelRouteCreateATunnelRouteWithCidrBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRouteComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelTunnelId>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
            pub fn virtual_network_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelVirtualNetworkId>>,
                T::Error: ::std::fmt::Display,
            {
                self.virtual_network_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for virtual_network_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelRouteCreateATunnelRouteWithCidrBody>
            for super::TunnelRouteCreateATunnelRouteWithCidrBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelRouteCreateATunnelRouteWithCidrBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    tunnel_id: value.tunnel_id?,
                    virtual_network_id: value.virtual_network_id?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelRouteCreateATunnelRouteWithCidrBody>
            for TunnelRouteCreateATunnelRouteWithCidrBody
        {
            fn from(value: super::TunnelRouteCreateATunnelRouteWithCidrBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    tunnel_id: Ok(value.tunnel_id),
                    virtual_network_id: Ok(value.virtual_network_id),
                }
            }
        }

    ///UUID of the route.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the route.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 36
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct TunnelRouteId(::std::string::String);

    impl ::std::ops::Deref for TunnelRouteId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelRouteId> for ::std::string::String {
        fn from(value: TunnelRouteId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for TunnelRouteId {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelRouteId {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelRouteId {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelRouteId {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for TunnelRouteId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::tunnel::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelRouteResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelRoute, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelRouteResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelRouteResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelRoute>,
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

        impl ::std::convert::TryFrom<TunnelRouteResponseSingle> for super::TunnelRouteResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelRouteResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelRouteResponseSingle> for TunnelRouteResponseSingle {
            fn from(value: super::TunnelRouteResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelRouteUpdateATunnelRouteBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelRouteComment>,
                ::std::string::String,
            >,
            network: ::std::result::Result<
                ::std::option::Option<super::TunnelIpNetwork>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelId>,
                ::std::string::String,
            >,
            virtual_network_id: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkIdComputedOptional>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelRouteUpdateATunnelRouteBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    network: Ok(Default::default()),
                    tunnel_id: Ok(Default::default()),
                    virtual_network_id: Ok(Default::default()),
                }
            }
        }

        impl TunnelRouteUpdateATunnelRouteBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRouteComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIpNetwork>>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
            pub fn virtual_network_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelVirtualNetworkIdComputedOptional>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.virtual_network_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for virtual_network_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelRouteUpdateATunnelRouteBody>
            for super::TunnelRouteUpdateATunnelRouteBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelRouteUpdateATunnelRouteBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    network: value.network?,
                    tunnel_id: value.tunnel_id?,
                    virtual_network_id: value.virtual_network_id?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelRouteUpdateATunnelRouteBody>
            for TunnelRouteUpdateATunnelRouteBody
        {
            fn from(value: super::TunnelRouteUpdateATunnelRouteBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    network: Ok(value.network),
                    tunnel_id: Ok(value.tunnel_id),
                    virtual_network_id: Ok(value.virtual_network_id),
                }
            }
        }

    ///Timestamp of when the tunnel connection was started.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Timestamp of when the tunnel connection was started.",
    ///  "examples": [
    ///    "2009-11-10T23:00:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelRunAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for TunnelRunAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelRunAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: TunnelRunAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for TunnelRunAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelRunAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelRunAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelRunAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelRunAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelSchemasApiResponseCommon {
            errors: ::std::result::Result<super::TunnelSchemasMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelSchemasMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelSchemasApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelSchemasApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSchemasMessages>,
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

        impl ::std::convert::TryFrom<TunnelSchemasApiResponseCommon>
            for super::TunnelSchemasApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSchemasApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSchemasApiResponseCommon>
            for TunnelSchemasApiResponseCommon
        {
            fn from(value: super::TunnelSchemasApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelSchemasApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::TunnelSchemasApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::TunnelSchemasMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelSchemasApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelSchemasApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::TunnelSchemasApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::TunnelSchemasMessages>,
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

        impl ::std::convert::TryFrom<TunnelSchemasApiResponseCommonFailure>
            for super::TunnelSchemasApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSchemasApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSchemasApiResponseCommonFailure>
            for TunnelSchemasApiResponseCommonFailure
        {
            fn from(value: super::TunnelSchemasApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelSchemasApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::TunnelSchemasApiResponseCommonFailureErrorsItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelSchemasApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl TunnelSchemasApiResponseCommonFailureErrorsItem {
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
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::TunnelSchemasApiResponseCommonFailureErrorsItemSource,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelSchemasApiResponseCommonFailureErrorsItem>
            for super::TunnelSchemasApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSchemasApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSchemasApiResponseCommonFailureErrorsItem>
            for TunnelSchemasApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::TunnelSchemasApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelSchemasApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelSchemasApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl TunnelSchemasApiResponseCommonFailureErrorsItemSource {
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelSchemasApiResponseCommonFailureErrorsItemSource>
            for super::TunnelSchemasApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSchemasApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSchemasApiResponseCommonFailureErrorsItemSource>
            for TunnelSchemasApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::TunnelSchemasApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///`TunnelSchemasApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/tunnel_schemas-api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelSchemasApiResponseSingle(pub TunnelSchemasApiResponseCommon);

    impl ::std::ops::Deref for TunnelSchemasApiResponseSingle {
        type Target = TunnelSchemasApiResponseCommon;
        fn deref(&self) -> &TunnelSchemasApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelSchemasApiResponseSingle> for TunnelSchemasApiResponseCommon {
        fn from(value: TunnelSchemasApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<TunnelSchemasApiResponseCommon> for TunnelSchemasApiResponseSingle {
        fn from(value: TunnelSchemasApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///The version of the Tunnel Configuration.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The version of the Tunnel Configuration.",
    ///  "type": "integer"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelSchemasConfigVersion(pub i64);

    impl ::std::ops::Deref for TunnelSchemasConfigVersion {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelSchemasConfigVersion> for i64 {
        fn from(value: TunnelSchemasConfigVersion) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for TunnelSchemasConfigVersion {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelSchemasConfigVersion {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelSchemasConfigVersion {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelSchemasConfigVersion {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelSchemasConfigVersion {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelSchemasConnection {
            client_id: ::std::result::Result<
                ::std::option::Option<super::TunnelClientId>,
                ::std::string::String,
            >,
            client_version: ::std::result::Result<
                ::std::option::Option<super::TunnelVersion>,
                ::std::string::String,
            >,
            colo_name: ::std::result::Result<
                ::std::option::Option<super::TunnelColoName>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelConnectionId>,
                ::std::string::String,
            >,
            is_pending_reconnect: ::std::result::Result<
                ::std::option::Option<super::TunnelIsPendingReconnect>,
                ::std::string::String,
            >,
            opened_at: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            origin_ip: ::std::result::Result<
                ::std::option::Option<super::TunnelIp>,
                ::std::string::String,
            >,
            uuid: ::std::result::Result<
                ::std::option::Option<super::TunnelConnectionId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelSchemasConnection {
            fn default() -> Self {
                Self {
                    client_id: Ok(Default::default()),
                    client_version: Ok(Default::default()),
                    colo_name: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_pending_reconnect: Ok(Default::default()),
                    opened_at: Ok(Default::default()),
                    origin_ip: Ok(Default::default()),
                    uuid: Ok(Default::default()),
                }
            }
        }

        impl TunnelSchemasConnection {
            pub fn client_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelClientId>>,
                T::Error: ::std::fmt::Display,
            {
                self.client_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for client_id: {e}"));
                self
            }
            pub fn client_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.client_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for client_version: {e}")
                });
                self
            }
            pub fn colo_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelColoName>>,
                T::Error: ::std::fmt::Display,
            {
                self.colo_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for colo_name: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnectionId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_pending_reconnect<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIsPendingReconnect>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_pending_reconnect = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_pending_reconnect: {e}")
                });
                self
            }
            pub fn opened_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.opened_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for opened_at: {e}"));
                self
            }
            pub fn origin_ip<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIp>>,
                T::Error: ::std::fmt::Display,
            {
                self.origin_ip = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for origin_ip: {e}"));
                self
            }
            pub fn uuid<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnectionId>>,
                T::Error: ::std::fmt::Display,
            {
                self.uuid = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for uuid: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelSchemasConnection> for super::TunnelSchemasConnection {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSchemasConnection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    client_id: value.client_id?,
                    client_version: value.client_version?,
                    colo_name: value.colo_name?,
                    id: value.id?,
                    is_pending_reconnect: value.is_pending_reconnect?,
                    opened_at: value.opened_at?,
                    origin_ip: value.origin_ip?,
                    uuid: value.uuid?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSchemasConnection> for TunnelSchemasConnection {
            fn from(value: super::TunnelSchemasConnection) -> Self {
                Self {
                    client_id: Ok(value.client_id),
                    client_version: Ok(value.client_version),
                    colo_name: Ok(value.colo_name),
                    id: Ok(value.id),
                    is_pending_reconnect: Ok(value.is_pending_reconnect),
                    opened_at: Ok(value.opened_at),
                    origin_ip: Ok(value.origin_ip),
                    uuid: Ok(value.uuid),
                }
            }
        }

    ///`TunnelSchemasMessages`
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
    ///      "documentation_url": {
    ///        "type": "string"
    ///      },
    ///      "message": {
    ///        "type": "string"
    ///      },
    ///      "source": {
    ///        "type": "object",
    ///        "properties": {
    ///          "pointer": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelSchemasMessages(pub ::std::vec::Vec<TunnelSchemasMessagesItem>);

    impl ::std::ops::Deref for TunnelSchemasMessages {
        type Target = ::std::vec::Vec<TunnelSchemasMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<TunnelSchemasMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelSchemasMessages> for ::std::vec::Vec<TunnelSchemasMessagesItem> {
        fn from(value: TunnelSchemasMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<TunnelSchemasMessagesItem>> for TunnelSchemasMessages {
        fn from(value: ::std::vec::Vec<TunnelSchemasMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelSchemasMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::TunnelSchemasMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelSchemasMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl TunnelSchemasMessagesItem {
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
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelSchemasMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelSchemasMessagesItem> for super::TunnelSchemasMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSchemasMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSchemasMessagesItem> for TunnelSchemasMessagesItem {
            fn from(value: super::TunnelSchemasMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelSchemasMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelSchemasMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl TunnelSchemasMessagesItemSource {
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelSchemasMessagesItemSource>
            for super::TunnelSchemasMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSchemasMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSchemasMessagesItemSource>
            for TunnelSchemasMessagesItemSource
        {
            fn from(value: super::TunnelSchemasMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///UUID of the tunnel.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the tunnel.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "maxLength": 36
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelSchemasTunnelId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelSchemasTunnelId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelSchemasTunnelId> for ::uuid::Uuid {
        fn from(value: TunnelSchemasTunnelId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelSchemasTunnelId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelSchemasTunnelId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelSchemasTunnelId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelSchemasTunnelId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelSchemasTunnelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelSubnet {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetComment>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetId>,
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
            subnet_type: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelSubnet {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_default_network: Ok(Default::default()),
                    name: Ok(Default::default()),
                    network: Ok(Default::default()),
                    subnet_type: Ok(Default::default()),
                }
            }
        }

        impl TunnelSubnet {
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
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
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
            pub fn subnet_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetType>>,
                T::Error: ::std::fmt::Display,
            {
                self.subnet_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subnet_type: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelSubnet> for super::TunnelSubnet {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSubnet,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                    network: value.network?,
                    subnet_type: value.subnet_type?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSubnet> for TunnelSubnet {
            fn from(value: super::TunnelSubnet) -> Self {
                Self {
                    comment: Ok(value.comment),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                    network: Ok(value.network),
                    subnet_type: Ok(value.subnet_type),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelSubnetComment(pub ::std::string::String);

    impl ::std::ops::Deref for TunnelSubnetComment {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelSubnetComment> for ::std::string::String {
        fn from(value: TunnelSubnetComment) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for TunnelSubnetComment {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelSubnetComment {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for TunnelSubnetComment {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The UUID of the subnet.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The UUID of the subnet.",
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelSubnetId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelSubnetId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelSubnetId> for ::uuid::Uuid {
        fn from(value: TunnelSubnetId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelSubnetId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelSubnetId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelSubnetId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelSubnetId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelSubnetId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If `true`, this is the default subnet for the account. There can only be
    /// one default subnet per account.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If `true`, this is the default subnet for the account.
    /// There can only be one default subnet per account.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelSubnetIsDefaultNetwork(pub bool);

    impl ::std::ops::Deref for TunnelSubnetIsDefaultNetwork {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelSubnetIsDefaultNetwork> for bool {
        fn from(value: TunnelSubnetIsDefaultNetwork) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for TunnelSubnetIsDefaultNetwork {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelSubnetIsDefaultNetwork {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelSubnetIsDefaultNetwork {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelSubnetIsDefaultNetwork {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelSubnetIsDefaultNetwork {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelSubnetResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result:
                ::std::result::Result<::std::vec::Vec<super::TunnelSubnet>, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelSubnetResponseCollection {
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

        impl TunnelSubnetResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelSubnet>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelSubnetResponseCollection>
            for super::TunnelSubnetResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSubnetResponseCollection,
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

        impl ::std::convert::From<super::TunnelSubnetResponseCollection>
            for TunnelSubnetResponseCollection
        {
            fn from(value: super::TunnelSubnetResponseCollection) -> Self {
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
        pub struct TunnelSubnetResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelSubnet, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelSubnetResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelSubnetResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSubnet>,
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

        impl ::std::convert::TryFrom<TunnelSubnetResponseSingle> for super::TunnelSubnetResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSubnetResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSubnetResponseSingle> for TunnelSubnetResponseSingle {
            fn from(value: super::TunnelSubnetResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelSubnetResponseSingleNullable {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::TunnelSubnetResponseSingleNullableResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelSubnetResponseSingleNullable {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelSubnetResponseSingleNullable {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelSubnetResponseSingleNullableResult>,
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

        impl ::std::convert::TryFrom<TunnelSubnetResponseSingleNullable>
            for super::TunnelSubnetResponseSingleNullable
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSubnetResponseSingleNullable,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSubnetResponseSingleNullable>
            for TunnelSubnetResponseSingleNullable
        {
            fn from(value: super::TunnelSubnetResponseSingleNullable) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelSubnetResponseSingleNullableResult {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetComment>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetId>,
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
            subnet_type: ::std::result::Result<
                ::std::option::Option<super::TunnelSubnetType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelSubnetResponseSingleNullableResult {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_default_network: Ok(Default::default()),
                    name: Ok(Default::default()),
                    network: Ok(Default::default()),
                    subnet_type: Ok(Default::default()),
                }
            }
        }

        impl TunnelSubnetResponseSingleNullableResult {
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
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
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
            pub fn subnet_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelSubnetType>>,
                T::Error: ::std::fmt::Display,
            {
                self.subnet_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subnet_type: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelSubnetResponseSingleNullableResult>
            for super::TunnelSubnetResponseSingleNullableResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelSubnetResponseSingleNullableResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                    network: value.network?,
                    subnet_type: value.subnet_type?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelSubnetResponseSingleNullableResult>
            for TunnelSubnetResponseSingleNullableResult
        {
            fn from(value: super::TunnelSubnetResponseSingleNullableResult) -> Self {
                Self {
                    comment: Ok(value.comment),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                    network: Ok(value.network),
                    subnet_type: Ok(value.subnet_type),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum TunnelSubnetType {
        #[serde(rename = "cloudflare_source")]
        CloudflareSource,
        #[serde(rename = "warp")]
        Warp,
    }

    impl ::std::fmt::Display for TunnelSubnetType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CloudflareSource => f.write_str("cloudflare_source"),
                Self::Warp => f.write_str("warp"),
            }
        }
    }

    impl ::std::str::FromStr for TunnelSubnetType {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            match value {
                "cloudflare_source" => Ok(Self::CloudflareSource),
                "warp" => Ok(Self::Warp),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelSubnetType {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelSubnetType {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelSubnetType {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelTeamnet {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelRouteComment>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelRouteId>,
                ::std::string::String,
            >,
            network: ::std::result::Result<
                ::std::option::Option<super::TunnelIpNetwork>,
                ::std::string::String,
            >,
            tun_type: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelType>,
                ::std::string::String,
            >,
            tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelId>,
                ::std::string::String,
            >,
            tunnel_name: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelName>,
                ::std::string::String,
            >,
            virtual_network_id: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkIdComputedOptional>,
                ::std::string::String,
            >,
            virtual_network_name: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelTeamnet {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    network: Ok(Default::default()),
                    tun_type: Ok(Default::default()),
                    tunnel_id: Ok(Default::default()),
                    tunnel_name: Ok(Default::default()),
                    virtual_network_id: Ok(Default::default()),
                    virtual_network_name: Ok(Default::default()),
                }
            }
        }

        impl TunnelTeamnet {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRouteComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRouteId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIpNetwork>>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
                self
            }
            pub fn tun_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelType>>,
                T::Error: ::std::fmt::Display,
            {
                self.tun_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tun_type: {e}"));
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
            pub fn tunnel_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelName>>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_name: {e}"));
                self
            }
            pub fn virtual_network_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelVirtualNetworkIdComputedOptional>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.virtual_network_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for virtual_network_id: {e}")
                });
                self
            }
            pub fn virtual_network_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelVirtualNetworkName>>,
                T::Error: ::std::fmt::Display,
            {
                self.virtual_network_name = value.try_into().map_err(|e| {
                    format!("error converting supplied value for virtual_network_name: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelTeamnet> for super::TunnelTeamnet {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTeamnet,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    network: value.network?,
                    tun_type: value.tun_type?,
                    tunnel_id: value.tunnel_id?,
                    tunnel_name: value.tunnel_name?,
                    virtual_network_id: value.virtual_network_id?,
                    virtual_network_name: value.virtual_network_name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelTeamnet> for TunnelTeamnet {
            fn from(value: super::TunnelTeamnet) -> Self {
                Self {
                    comment: Ok(value.comment),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    network: Ok(value.network),
                    tun_type: Ok(value.tun_type),
                    tunnel_id: Ok(value.tunnel_id),
                    tunnel_name: Ok(value.tunnel_name),
                    virtual_network_id: Ok(value.virtual_network_id),
                    virtual_network_name: Ok(value.virtual_network_name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelTeamnetResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result:
                ::std::result::Result<::std::vec::Vec<super::TunnelTeamnet>, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelTeamnetResponseCollection {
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

        impl TunnelTeamnetResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelTeamnet>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelTeamnetResponseCollection>
            for super::TunnelTeamnetResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTeamnetResponseCollection,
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

        impl ::std::convert::From<super::TunnelTeamnetResponseCollection>
            for TunnelTeamnetResponseCollection
        {
            fn from(value: super::TunnelTeamnetResponseCollection) -> Self {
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
        pub struct TunnelTeamnetResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelTeamnet, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelTeamnetResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelTeamnetResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelTeamnet>,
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

        impl ::std::convert::TryFrom<TunnelTeamnetResponseSingle> for super::TunnelTeamnetResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTeamnetResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelTeamnetResponseSingle> for TunnelTeamnetResponseSingle {
            fn from(value: super::TunnelTeamnetResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`TunnelTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for TunnelTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: TunnelTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for TunnelTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelTunnelClient {
            arch: ::std::result::Result<
                ::std::option::Option<super::TunnelArch>,
                ::std::string::String,
            >,
            config_version: ::std::result::Result<
                ::std::option::Option<super::TunnelConfigVersion>,
                ::std::string::String,
            >,
            conns: ::std::result::Result<
                ::std::option::Option<super::TunnelConnections>,
                ::std::string::String,
            >,
            features: ::std::result::Result<
                ::std::option::Option<super::TunnelFeatures>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelConnectionId>,
                ::std::string::String,
            >,
            run_at: ::std::result::Result<
                ::std::option::Option<super::TunnelRunAt>,
                ::std::string::String,
            >,
            version: ::std::result::Result<
                ::std::option::Option<super::TunnelVersion>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelTunnelClient {
            fn default() -> Self {
                Self {
                    arch: Ok(Default::default()),
                    config_version: Ok(Default::default()),
                    conns: Ok(Default::default()),
                    features: Ok(Default::default()),
                    id: Ok(Default::default()),
                    run_at: Ok(Default::default()),
                    version: Ok(Default::default()),
                }
            }
        }

        impl TunnelTunnelClient {
            pub fn arch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelArch>>,
                T::Error: ::std::fmt::Display,
            {
                self.arch = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for arch: {e}"));
                self
            }
            pub fn config_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConfigVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.config_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for config_version: {e}")
                });
                self
            }
            pub fn conns<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnections>>,
                T::Error: ::std::fmt::Display,
            {
                self.conns = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for conns: {e}"));
                self
            }
            pub fn features<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelFeatures>>,
                T::Error: ::std::fmt::Display,
            {
                self.features = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for features: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnectionId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn run_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelRunAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.run_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for run_at: {e}"));
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for version: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelTunnelClient> for super::TunnelTunnelClient {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelClient,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    arch: value.arch?,
                    config_version: value.config_version?,
                    conns: value.conns?,
                    features: value.features?,
                    id: value.id?,
                    run_at: value.run_at?,
                    version: value.version?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelTunnelClient> for TunnelTunnelClient {
            fn from(value: super::TunnelTunnelClient) -> Self {
                Self {
                    arch: Ok(value.arch),
                    config_version: Ok(value.config_version),
                    conns: Ok(value.conns),
                    features: Ok(value.features),
                    id: Ok(value.id),
                    run_at: Ok(value.run_at),
                    version: Ok(value.version),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelTunnelClientResponse {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelTunnelClient, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelTunnelClientResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelTunnelClientResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelTunnelClient>,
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

        impl ::std::convert::TryFrom<TunnelTunnelClientResponse> for super::TunnelTunnelClientResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelClientResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelTunnelClientResponse> for TunnelTunnelClientResponse {
            fn from(value: super::TunnelTunnelClientResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelTunnelConnectionsResponse {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelTunnelClient>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelTunnelConnectionsResponse {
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

        impl TunnelTunnelConnectionsResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelTunnelClient>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelTunnelConnectionsResponse>
            for super::TunnelTunnelConnectionsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelConnectionsResponse,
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

        impl ::std::convert::From<super::TunnelTunnelConnectionsResponse>
            for TunnelTunnelConnectionsResponse
        {
            fn from(value: super::TunnelTunnelConnectionsResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

    ///UUID of the tunnel.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the tunnel.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelTunnelId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelTunnelId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelTunnelId> for ::uuid::Uuid {
        fn from(value: TunnelTunnelId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelTunnelId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelTunnelId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelTunnelId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelTunnelId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelTunnelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelTunnelLink {
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            linked_tunnel_id: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelTunnelLink {
            fn default() -> Self {
                Self {
                    created_at: Ok(Default::default()),
                    linked_tunnel_id: Ok(Default::default()),
                }
            }
        }

        impl TunnelTunnelLink {
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn linked_tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.linked_tunnel_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for linked_tunnel_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelTunnelLink> for super::TunnelTunnelLink {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelLink,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_at: value.created_at?,
                    linked_tunnel_id: value.linked_tunnel_id?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelTunnelLink> for TunnelTunnelLink {
            fn from(value: super::TunnelTunnelLink) -> Self {
                Self {
                    created_at: Ok(value.created_at),
                    linked_tunnel_id: Ok(value.linked_tunnel_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelTunnelLinksResponse {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelTunnelLink>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelTunnelLinksResponse {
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

        impl TunnelTunnelLinksResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelTunnelLink>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelTunnelLinksResponse> for super::TunnelTunnelLinksResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelLinksResponse,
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

        impl ::std::convert::From<super::TunnelTunnelLinksResponse> for TunnelTunnelLinksResponse {
            fn from(value: super::TunnelTunnelLinksResponse) -> Self {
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
    #[serde(transparent)]
    pub struct TunnelTunnelName(pub ::std::string::String);

    impl ::std::ops::Deref for TunnelTunnelName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelTunnelName> for ::std::string::String {
        fn from(value: TunnelTunnelName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for TunnelTunnelName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelTunnelName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for TunnelTunnelName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelTunnelResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelTunnelResponseCollectionResultItem>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelTunnelResponseCollection {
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

        impl TunnelTunnelResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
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
                    ::std::vec::Vec<super::TunnelTunnelResponseCollectionResultItem>,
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
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelTunnelResponseCollection>
            for super::TunnelTunnelResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelResponseCollection,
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

        impl ::std::convert::From<super::TunnelTunnelResponseCollection>
            for TunnelTunnelResponseCollection
        {
            fn from(value: super::TunnelTunnelResponseCollection) -> Self {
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
        pub struct TunnelTunnelResponseCollectionResultItem {
            subtype_0: ::std::result::Result<
                ::std::option::Option<super::TunnelCfdTunnel>,
                ::std::string::String,
            >,
            subtype_1: ::std::result::Result<
                ::std::option::Option<super::TunnelWarpConnectorTunnel>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelTunnelResponseCollectionResultItem {
            fn default() -> Self {
                Self {
                    subtype_0: Ok(Default::default()),
                    subtype_1: Ok(Default::default()),
                }
            }
        }

        impl TunnelTunnelResponseCollectionResultItem {
            pub fn subtype_0<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCfdTunnel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_0 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
                self
            }
            pub fn subtype_1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelWarpConnectorTunnel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_1 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelTunnelResponseCollectionResultItem>
            for super::TunnelTunnelResponseCollectionResultItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelResponseCollectionResultItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    subtype_0: value.subtype_0?,
                    subtype_1: value.subtype_1?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelTunnelResponseCollectionResultItem>
            for TunnelTunnelResponseCollectionResultItem
        {
            fn from(value: super::TunnelTunnelResponseCollectionResultItem) -> Self {
                Self {
                    subtype_0: Ok(value.subtype_0),
                    subtype_1: Ok(value.subtype_1),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelTunnelResponseToken {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelTunnelToken, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelTunnelResponseToken {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelTunnelResponseToken {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelTunnelToken>,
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

        impl ::std::convert::TryFrom<TunnelTunnelResponseToken> for super::TunnelTunnelResponseToken {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelTunnelResponseToken,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelTunnelResponseToken> for TunnelTunnelResponseToken {
            fn from(value: super::TunnelTunnelResponseToken) -> Self {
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
    pub struct TunnelTunnelSecret(pub ::std::string::String);

    impl ::std::ops::Deref for TunnelTunnelSecret {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelTunnelSecret> for ::std::string::String {
        fn from(value: TunnelTunnelSecret) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for TunnelTunnelSecret {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelTunnelSecret {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for TunnelTunnelSecret {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelVirtualNetwork {
            comment:
                ::std::result::Result<super::TunnelVirtualNetworkComment, ::std::string::String>,
            created_at: ::std::result::Result<super::TunnelCreatedAt, ::std::string::String>,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::TunnelVirtualNetworkId, ::std::string::String>,
            is_default_network:
                ::std::result::Result<super::TunnelIsDefaultNetwork, ::std::string::String>,
            name: ::std::result::Result<super::TunnelVirtualNetworkName, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelVirtualNetwork {
            fn default() -> Self {
                Self {
                    comment: Err("no value supplied for comment".to_string()),
                    created_at: Err("no value supplied for created_at".to_string()),
                    deleted_at: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    is_default_network: Err("no value supplied for is_default_network".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl TunnelVirtualNetwork {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelVirtualNetworkComment>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelCreatedAt>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelVirtualNetworkId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_default_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelIsDefaultNetwork>,
                T::Error: ::std::fmt::Display,
            {
                self.is_default_network = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_default_network: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelVirtualNetworkName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelVirtualNetwork> for super::TunnelVirtualNetwork {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelVirtualNetwork,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelVirtualNetwork> for TunnelVirtualNetwork {
            fn from(value: super::TunnelVirtualNetwork) -> Self {
                Self {
                    comment: Ok(value.comment),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                }
            }
        }

    ///Optional remark describing the virtual network.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Optional remark describing the virtual network.",
    ///  "examples": [
    ///    "Staging VPC for data science"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 256,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct TunnelVirtualNetworkComment(::std::string::String);

    impl ::std::ops::Deref for TunnelVirtualNetworkComment {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelVirtualNetworkComment> for ::std::string::String {
        fn from(value: TunnelVirtualNetworkComment) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for TunnelVirtualNetworkComment {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            if value.chars().count() > 256usize {
                return Err("longer than 256 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelVirtualNetworkComment {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelVirtualNetworkComment {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelVirtualNetworkComment {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for TunnelVirtualNetworkComment {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::tunnel::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelVirtualNetworkCreateAVirtualNetworkBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkComment>,
                ::std::string::String,
            >,
            is_default: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            is_default_network: ::std::result::Result<
                ::std::option::Option<super::TunnelIsDefaultNetworkOptional>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::TunnelVirtualNetworkName, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelVirtualNetworkCreateAVirtualNetworkBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    is_default: Ok(Default::default()),
                    is_default_network: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl TunnelVirtualNetworkCreateAVirtualNetworkBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelVirtualNetworkComment>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn is_default<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_default = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for is_default: {e}"));
                self
            }
            pub fn is_default_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelIsDefaultNetworkOptional>,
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
                T: ::std::convert::TryInto<super::TunnelVirtualNetworkName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelVirtualNetworkCreateAVirtualNetworkBody>
            for super::TunnelVirtualNetworkCreateAVirtualNetworkBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelVirtualNetworkCreateAVirtualNetworkBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    is_default: value.is_default?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelVirtualNetworkCreateAVirtualNetworkBody>
            for TunnelVirtualNetworkCreateAVirtualNetworkBody
        {
            fn from(value: super::TunnelVirtualNetworkCreateAVirtualNetworkBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    is_default: Ok(value.is_default),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelVirtualNetworkGetBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkComment>,
                ::std::string::String,
            >,
            is_default_network: ::std::result::Result<
                ::std::option::Option<super::TunnelIsDefaultNetwork>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelVirtualNetworkGetBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    is_default_network: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl TunnelVirtualNetworkGetBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelVirtualNetworkComment>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn is_default_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelIsDefaultNetwork>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_default_network = value.try_into().map_err(|e| {
                    format!("error converting supplied value for is_default_network: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelVirtualNetworkName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelVirtualNetworkGetBody> for super::TunnelVirtualNetworkGetBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelVirtualNetworkGetBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelVirtualNetworkGetBody> for TunnelVirtualNetworkGetBody {
            fn from(value: super::TunnelVirtualNetworkGetBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                }
            }
        }

    ///UUID of the virtual network.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the virtual network.",
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelVirtualNetworkId(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelVirtualNetworkId {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelVirtualNetworkId> for ::uuid::Uuid {
        fn from(value: TunnelVirtualNetworkId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelVirtualNetworkId {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelVirtualNetworkId {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelVirtualNetworkId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelVirtualNetworkId {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelVirtualNetworkId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///UUID of the virtual network.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID of the virtual network.",
    ///  "examples": [
    ///    "f70ff985-a4ef-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "format": "uuid",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelVirtualNetworkIdComputedOptional(pub ::uuid::Uuid);

    impl ::std::ops::Deref for TunnelVirtualNetworkIdComputedOptional {
        type Target = ::uuid::Uuid;
        fn deref(&self) -> &::uuid::Uuid {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelVirtualNetworkIdComputedOptional> for ::uuid::Uuid {
        fn from(value: TunnelVirtualNetworkIdComputedOptional) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::uuid::Uuid> for TunnelVirtualNetworkIdComputedOptional {
        fn from(value: ::uuid::Uuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelVirtualNetworkIdComputedOptional {
        type Err = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelVirtualNetworkIdComputedOptional {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelVirtualNetworkIdComputedOptional {
        type Error = <::uuid::Uuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelVirtualNetworkIdComputedOptional {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A user-friendly name for the virtual network.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A user-friendly name for the virtual network.",
    ///  "examples": [
    ///    "us-east-1-vpc"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 256,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct TunnelVirtualNetworkName(::std::string::String);

    impl ::std::ops::Deref for TunnelVirtualNetworkName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelVirtualNetworkName> for ::std::string::String {
        fn from(value: TunnelVirtualNetworkName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for TunnelVirtualNetworkName {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            if value.chars().count() > 256usize {
                return Err("longer than 256 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelVirtualNetworkName {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelVirtualNetworkName {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelVirtualNetworkName {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for TunnelVirtualNetworkName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::tunnel::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct TunnelVirtualNetworkUpdateBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkComment>,
                ::std::string::String,
            >,
            is_default_network: ::std::result::Result<
                ::std::option::Option<super::TunnelIsDefaultNetworkOptional>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelVirtualNetworkUpdateBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    is_default_network: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl TunnelVirtualNetworkUpdateBody {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelVirtualNetworkComment>,
                >,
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
                    ::std::option::Option<super::TunnelIsDefaultNetworkOptional>,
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
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelVirtualNetworkName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelVirtualNetworkUpdateBody>
            for super::TunnelVirtualNetworkUpdateBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelVirtualNetworkUpdateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    is_default_network: value.is_default_network?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelVirtualNetworkUpdateBody>
            for TunnelVirtualNetworkUpdateBody
        {
            fn from(value: super::TunnelVirtualNetworkUpdateBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    is_default_network: Ok(value.is_default_network),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelVnetResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelVirtualNetwork>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelVnetResponseCollection {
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

        impl TunnelVnetResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelVirtualNetwork>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelVnetResponseCollection> for super::TunnelVnetResponseCollection {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelVnetResponseCollection,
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

        impl ::std::convert::From<super::TunnelVnetResponseCollection> for TunnelVnetResponseCollection {
            fn from(value: super::TunnelVnetResponseCollection) -> Self {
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
        pub struct TunnelVnetResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelVirtualNetwork, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelVnetResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelVnetResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelVirtualNetwork>,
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

        impl ::std::convert::TryFrom<TunnelVnetResponseSingle> for super::TunnelVnetResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelVnetResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelVnetResponseSingle> for TunnelVnetResponseSingle {
            fn from(value: super::TunnelVnetResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelWarpConnectorResponseCollection {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::TunnelWarpConnectorTunnel>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::TunnelResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelWarpConnectorResponseCollection {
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

        impl TunnelWarpConnectorResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::TunnelWarpConnectorTunnel>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelResultInfo>>,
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

        impl ::std::convert::TryFrom<TunnelWarpConnectorResponseCollection>
            for super::TunnelWarpConnectorResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelWarpConnectorResponseCollection,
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

        impl ::std::convert::From<super::TunnelWarpConnectorResponseCollection>
            for TunnelWarpConnectorResponseCollection
        {
            fn from(value: super::TunnelWarpConnectorResponseCollection) -> Self {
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
        pub struct TunnelWarpConnectorResponseSingle {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<super::TunnelWarpConnectorTunnel, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelWarpConnectorResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelWarpConnectorResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelWarpConnectorTunnel>,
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

        impl ::std::convert::TryFrom<TunnelWarpConnectorResponseSingle>
            for super::TunnelWarpConnectorResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelWarpConnectorResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelWarpConnectorResponseSingle>
            for TunnelWarpConnectorResponseSingle
        {
            fn from(value: super::TunnelWarpConnectorResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelWarpConnectorTunnel {
            account_tag: ::std::result::Result<
                ::std::option::Option<super::TunnelAccountId>,
                ::std::string::String,
            >,
            connections: ::std::result::Result<
                ::std::option::Option<super::TunnelConnectionsDeprecated>,
                ::std::string::String,
            >,
            conns_active_at: ::std::result::Result<
                ::std::option::Option<super::TunnelConnsActiveAt>,
                ::std::string::String,
            >,
            conns_inactive_at: ::std::result::Result<
                ::std::option::Option<super::TunnelConnsInactiveAt>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::TunnelCreatedAt>,
                ::std::string::String,
            >,
            deleted_at: ::std::result::Result<
                ::std::option::Option<super::TunnelDeletedAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelId>,
                ::std::string::String,
            >,
            metadata: ::std::result::Result<
                ::std::option::Option<super::TunnelMetadata>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelName>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::TunnelStatus>,
                ::std::string::String,
            >,
            tun_type: ::std::result::Result<
                ::std::option::Option<super::TunnelTunnelType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelWarpConnectorTunnel {
            fn default() -> Self {
                Self {
                    account_tag: Ok(Default::default()),
                    connections: Ok(Default::default()),
                    conns_active_at: Ok(Default::default()),
                    conns_inactive_at: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    deleted_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    metadata: Ok(Default::default()),
                    name: Ok(Default::default()),
                    status: Ok(Default::default()),
                    tun_type: Ok(Default::default()),
                }
            }
        }

        impl TunnelWarpConnectorTunnel {
            pub fn account_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelAccountId>>,
                T::Error: ::std::fmt::Display,
            {
                self.account_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_tag: {e}"));
                self
            }
            pub fn connections<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::TunnelConnectionsDeprecated>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.connections = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connections: {e}"));
                self
            }
            pub fn conns_active_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnsActiveAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.conns_active_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for conns_active_at: {e}")
                });
                self
            }
            pub fn conns_inactive_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelConnsInactiveAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.conns_inactive_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for conns_inactive_at: {e}")
                });
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn deleted_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelDeletedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.deleted_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for deleted_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelMetadata>>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn tun_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::TunnelTunnelType>>,
                T::Error: ::std::fmt::Display,
            {
                self.tun_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tun_type: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<TunnelWarpConnectorTunnel> for super::TunnelWarpConnectorTunnel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelWarpConnectorTunnel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_tag: value.account_tag?,
                    connections: value.connections?,
                    conns_active_at: value.conns_active_at?,
                    conns_inactive_at: value.conns_inactive_at?,
                    created_at: value.created_at?,
                    deleted_at: value.deleted_at?,
                    id: value.id?,
                    metadata: value.metadata?,
                    name: value.name?,
                    status: value.status?,
                    tun_type: value.tun_type?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelWarpConnectorTunnel> for TunnelWarpConnectorTunnel {
            fn from(value: super::TunnelWarpConnectorTunnel) -> Self {
                Self {
                    account_tag: Ok(value.account_tag),
                    connections: Ok(value.connections),
                    conns_active_at: Ok(value.conns_active_at),
                    conns_inactive_at: Ok(value.conns_inactive_at),
                    created_at: Ok(value.created_at),
                    deleted_at: Ok(value.deleted_at),
                    id: Ok(value.id),
                    metadata: Ok(value.metadata),
                    name: Ok(value.name),
                    status: Ok(value.status),
                    tun_type: Ok(value.tun_type),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelZeroTrustConnectivitySettingsResponse {
            errors: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            messages: ::std::result::Result<super::TunnelMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::TunnelZeroTrustConnectivitySettingsResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for TunnelZeroTrustConnectivitySettingsResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl TunnelZeroTrustConnectivitySettingsResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::TunnelMessages>,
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
                    super::TunnelZeroTrustConnectivitySettingsResponseResult,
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

        impl ::std::convert::TryFrom<TunnelZeroTrustConnectivitySettingsResponse>
            for super::TunnelZeroTrustConnectivitySettingsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelZeroTrustConnectivitySettingsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelZeroTrustConnectivitySettingsResponse>
            for TunnelZeroTrustConnectivitySettingsResponse
        {
            fn from(value: super::TunnelZeroTrustConnectivitySettingsResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct TunnelZeroTrustConnectivitySettingsResponseResult {
            icmp_proxy_enabled: ::std::result::Result<
                ::std::option::Option<super::TunnelIcmpProxyEnabled>,
                ::std::string::String,
            >,
            offramp_warp_enabled: ::std::result::Result<
                ::std::option::Option<super::TunnelOfframpWarpEnabled>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelZeroTrustConnectivitySettingsResponseResult {
            fn default() -> Self {
                Self {
                    icmp_proxy_enabled: Ok(Default::default()),
                    offramp_warp_enabled: Ok(Default::default()),
                }
            }
        }

        impl TunnelZeroTrustConnectivitySettingsResponseResult {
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

        impl ::std::convert::TryFrom<TunnelZeroTrustConnectivitySettingsResponseResult>
            for super::TunnelZeroTrustConnectivitySettingsResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelZeroTrustConnectivitySettingsResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    icmp_proxy_enabled: value.icmp_proxy_enabled?,
                    offramp_warp_enabled: value.offramp_warp_enabled?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelZeroTrustConnectivitySettingsResponseResult>
            for TunnelZeroTrustConnectivitySettingsResponseResult
        {
            fn from(value: super::TunnelZeroTrustConnectivitySettingsResponseResult) -> Self {
                Self {
                    icmp_proxy_enabled: Ok(value.icmp_proxy_enabled),
                    offramp_warp_enabled: Ok(value.offramp_warp_enabled),
                }
            }
        }
