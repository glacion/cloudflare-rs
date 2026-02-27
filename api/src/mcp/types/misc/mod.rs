use crate::mcp::types::*;

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiCreatePortalsBody {
            description: ::std::result::Result<
                ::std::option::Option<super::McpPortalsApiCreatePortalsBodyDescription>,
                ::std::string::String,
            >,
            hostname: ::std::result::Result<
                super::McpPortalsApiCreatePortalsBodyHostname,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                super::McpPortalsApiCreatePortalsBodyId,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::McpPortalsApiCreatePortalsBodyName,
                ::std::string::String,
            >,
            secure_web_gateway:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            servers: ::std::result::Result<
                ::std::vec::Vec<super::McpPortalsApiCreatePortalsBodyServersItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for McpPortalsApiCreatePortalsBody {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    hostname: Err("no value supplied for hostname".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    secure_web_gateway: Ok(Default::default()),
                    servers: Ok(Default::default()),
                }
            }
        }

        impl McpPortalsApiCreatePortalsBody {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::McpPortalsApiCreatePortalsBodyDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn hostname<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::McpPortalsApiCreatePortalsBodyHostname>,
                T::Error: ::std::fmt::Display,
            {
                self.hostname = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostname: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::McpPortalsApiCreatePortalsBodyId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::McpPortalsApiCreatePortalsBodyName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn secure_web_gateway<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.secure_web_gateway = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secure_web_gateway: {e}")
                });
                self
            }
            pub fn servers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::McpPortalsApiCreatePortalsBodyServersItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.servers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for servers: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpPortalsApiCreatePortalsBody>
            for super::McpPortalsApiCreatePortalsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiCreatePortalsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    hostname: value.hostname?,
                    id: value.id?,
                    name: value.name?,
                    secure_web_gateway: value.secure_web_gateway?,
                    servers: value.servers?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiCreatePortalsBody>
            for McpPortalsApiCreatePortalsBody
        {
            fn from(value: super::McpPortalsApiCreatePortalsBody) -> Self {
                Self {
                    description: Ok(value.description),
                    hostname: Ok(value.hostname),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    secure_web_gateway: Ok(value.secure_web_gateway),
                    servers: Ok(value.servers),
                }
            }
        }

    ///`McpPortalsApiCreatePortalsBodyDescription`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "This is my custom MCP Portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 512
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreatePortalsBodyDescription(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreatePortalsBodyDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreatePortalsBodyDescription> for ::std::string::String {
        fn from(value: McpPortalsApiCreatePortalsBodyDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreatePortalsBodyDescription {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 512usize {
                return Err("longer than 512 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreatePortalsBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreatePortalsBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreatePortalsBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreatePortalsBodyDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`McpPortalsApiCreatePortalsBodyHostname`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "exmaple.com"
    ///  ],
    ///  "type": "string",
    ///  "pattern":
    /// "^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])\\.)*
    /// ([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9])$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreatePortalsBodyHostname(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreatePortalsBodyHostname {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreatePortalsBodyHostname> for ::std::string::String {
        fn from(value: McpPortalsApiCreatePortalsBodyHostname) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreatePortalsBodyHostname {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(
                || {
                    :: regress :: Regex :: new ("^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])\\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9])$") . unwrap ()
                },
            );
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])\\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9])$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreatePortalsBodyHostname {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreatePortalsBodyHostname {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreatePortalsBodyHostname {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreatePortalsBodyHostname {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///portal id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "portal id",
    ///  "examples": [
    ///    "my-mcp-portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreatePortalsBodyId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreatePortalsBodyId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreatePortalsBodyId> for ::std::string::String {
        fn from(value: McpPortalsApiCreatePortalsBodyId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreatePortalsBodyId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreatePortalsBodyId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreatePortalsBodyId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreatePortalsBodyId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreatePortalsBodyId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`McpPortalsApiCreatePortalsBodyName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "My MCP Portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 350
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreatePortalsBodyName(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreatePortalsBodyName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreatePortalsBodyName> for ::std::string::String {
        fn from(value: McpPortalsApiCreatePortalsBodyName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreatePortalsBodyName {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 350usize {
                return Err("longer than 350 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreatePortalsBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreatePortalsBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreatePortalsBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreatePortalsBodyName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiCreatePortalsBodyServersItem {
            default_disabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            on_behalf: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            server_id: ::std::result::Result<
                super::McpPortalsApiCreatePortalsBodyServersItemServerId,
                ::std::string::String,
            >,
            updated_prompts: ::std::result::Result<
                ::std::vec::Vec<super::McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem>,
                ::std::string::String,
            >,
            updated_tools: ::std::result::Result<
                ::std::vec::Vec<super::McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for McpPortalsApiCreatePortalsBodyServersItem {
            fn default() -> Self {
                Self {
                    default_disabled: Ok(Default::default()),
                    on_behalf: Ok(Default::default()),
                    server_id: Err("no value supplied for server_id".to_string()),
                    updated_prompts: Ok(Default::default()),
                    updated_tools: Ok(Default::default()),
                }
            }
        }

        impl McpPortalsApiCreatePortalsBodyServersItem {
            pub fn default_disabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.default_disabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for default_disabled: {e}")
                });
                self
            }
            pub fn on_behalf<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.on_behalf = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for on_behalf: {e}"));
                self
            }
            pub fn server_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::McpPortalsApiCreatePortalsBodyServersItemServerId,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.server_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for server_id: {e}"));
                self
            }
            pub fn updated_prompts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_prompts = value.try_into().map_err(|e| {
                    format!("error converting supplied value for updated_prompts: {e}")
                });
                self
            }
            pub fn updated_tools<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_tools = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_tools: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpPortalsApiCreatePortalsBodyServersItem>
            for super::McpPortalsApiCreatePortalsBodyServersItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiCreatePortalsBodyServersItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    default_disabled: value.default_disabled?,
                    on_behalf: value.on_behalf?,
                    server_id: value.server_id?,
                    updated_prompts: value.updated_prompts?,
                    updated_tools: value.updated_tools?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiCreatePortalsBodyServersItem>
            for McpPortalsApiCreatePortalsBodyServersItem
        {
            fn from(value: super::McpPortalsApiCreatePortalsBodyServersItem) -> Self {
                Self {
                    default_disabled: Ok(value.default_disabled),
                    on_behalf: Ok(value.on_behalf),
                    server_id: Ok(value.server_id),
                    updated_prompts: Ok(value.updated_prompts),
                    updated_tools: Ok(value.updated_tools),
                }
            }
        }

    ///server id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "server id",
    ///  "examples": [
    ///    "my-mcp-server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreatePortalsBodyServersItemServerId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreatePortalsBodyServersItemServerId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreatePortalsBodyServersItemServerId>
        for ::std::string::String
    {
        fn from(value: McpPortalsApiCreatePortalsBodyServersItemServerId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreatePortalsBodyServersItemServerId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreatePortalsBodyServersItemServerId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreatePortalsBodyServersItemServerId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem {
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem {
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

        impl ::std::convert::TryFrom<McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem>
            for super::McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiCreatePortalsBodyServersItemUpdatedPromptsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    enabled: value.enabled?,
                    name: value.name?,
                })
            }
        }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem {
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem {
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

        impl ::std::convert::TryFrom<McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem>
            for super::McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    enabled: value.enabled?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem>
            for McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem
        {
            fn from(
                value: super::McpPortalsApiCreatePortalsBodyServersItemUpdatedToolsItem,
            ) -> Self {
                Self {
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiCreateServersBody {
            auth_credentials: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            auth_type: ::std::result::Result<
                super::McpPortalsApiCreateServersBodyAuthType,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::McpPortalsApiCreateServersBodyDescription>,
                ::std::string::String,
            >,
            hostname: ::std::result::Result<::std::string::String, ::std::string::String>,
            id: ::std::result::Result<
                super::McpPortalsApiCreateServersBodyId,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::McpPortalsApiCreateServersBodyName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for McpPortalsApiCreateServersBody {
            fn default() -> Self {
                Self {
                    auth_credentials: Ok(Default::default()),
                    auth_type: Err("no value supplied for auth_type".to_string()),
                    description: Ok(Default::default()),
                    hostname: Err("no value supplied for hostname".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl McpPortalsApiCreateServersBody {
            pub fn auth_credentials<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.auth_credentials = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auth_credentials: {e}")
                });
                self
            }
            pub fn auth_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::McpPortalsApiCreateServersBodyAuthType>,
                T::Error: ::std::fmt::Display,
            {
                self.auth_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for auth_type: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::McpPortalsApiCreateServersBodyDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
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
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::McpPortalsApiCreateServersBodyId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::McpPortalsApiCreateServersBodyName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpPortalsApiCreateServersBody>
            for super::McpPortalsApiCreateServersBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiCreateServersBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    auth_credentials: value.auth_credentials?,
                    auth_type: value.auth_type?,
                    description: value.description?,
                    hostname: value.hostname?,
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiCreateServersBody>
            for McpPortalsApiCreateServersBody
        {
            fn from(value: super::McpPortalsApiCreateServersBody) -> Self {
                Self {
                    auth_credentials: Ok(value.auth_credentials),
                    auth_type: Ok(value.auth_type),
                    description: Ok(value.description),
                    hostname: Ok(value.hostname),
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum McpPortalsApiCreateServersBodyAuthType {
        #[serde(rename = "oauth")]
        Oauth,
        #[serde(rename = "bearer")]
        Bearer,
        #[serde(rename = "unauthenticated")]
        Unauthenticated,
    }

    impl ::std::fmt::Display for McpPortalsApiCreateServersBodyAuthType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Oauth => f.write_str("oauth"),
                Self::Bearer => f.write_str("bearer"),
                Self::Unauthenticated => f.write_str("unauthenticated"),
            }
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreateServersBodyAuthType {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            match value {
                "oauth" => Ok(Self::Oauth),
                "bearer" => Ok(Self::Bearer),
                "unauthenticated" => Ok(Self::Unauthenticated),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreateServersBodyAuthType {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreateServersBodyAuthType {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreateServersBodyAuthType {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`McpPortalsApiCreateServersBodyDescription`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "This is one remote mcp server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 512
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreateServersBodyDescription(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreateServersBodyDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreateServersBodyDescription> for ::std::string::String {
        fn from(value: McpPortalsApiCreateServersBodyDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreateServersBodyDescription {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 512usize {
                return Err("longer than 512 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreateServersBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreateServersBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreateServersBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreateServersBodyDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///server id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "server id",
    ///  "examples": [
    ///    "my-mcp-server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreateServersBodyId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreateServersBodyId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreateServersBodyId> for ::std::string::String {
        fn from(value: McpPortalsApiCreateServersBodyId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreateServersBodyId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreateServersBodyId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreateServersBodyId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreateServersBodyId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreateServersBodyId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`McpPortalsApiCreateServersBodyName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "My MCP Server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 350
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiCreateServersBodyName(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiCreateServersBodyName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiCreateServersBodyName> for ::std::string::String {
        fn from(value: McpPortalsApiCreateServersBodyName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiCreateServersBodyName {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 350usize {
                return Err("longer than 350 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiCreateServersBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiCreateServersBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiCreateServersBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiCreateServersBodyName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///portal id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "portal id",
    ///  "examples": [
    ///    "my-mcp-portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiDeletePortalsId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiDeletePortalsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiDeletePortalsId> for ::std::string::String {
        fn from(value: McpPortalsApiDeletePortalsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiDeletePortalsId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiDeletePortalsId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiDeletePortalsId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiDeletePortalsId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiDeletePortalsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///server id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "server id",
    ///  "examples": [
    ///    "my-mcp-server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiDeleteServersId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiDeleteServersId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiDeleteServersId> for ::std::string::String {
        fn from(value: McpPortalsApiDeleteServersId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiDeleteServersId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiDeleteServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiDeleteServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiDeleteServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiDeleteServersId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///portal id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "portal id",
    ///  "examples": [
    ///    "my-mcp-portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiFetchGatewaysId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiFetchGatewaysId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiFetchGatewaysId> for ::std::string::String {
        fn from(value: McpPortalsApiFetchGatewaysId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiFetchGatewaysId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiFetchGatewaysId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiFetchGatewaysId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiFetchGatewaysId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiFetchGatewaysId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///server id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "server id",
    ///  "examples": [
    ///    "my-mcp-server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiFetchServersId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiFetchServersId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiFetchServersId> for ::std::string::String {
        fn from(value: McpPortalsApiFetchServersId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiFetchServersId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiFetchServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiFetchServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiFetchServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiFetchServersId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///portal id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "portal id",
    ///  "examples": [
    ///    "my-mcp-portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiSyncServerId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiSyncServerId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiSyncServerId> for ::std::string::String {
        fn from(value: McpPortalsApiSyncServerId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiSyncServerId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiSyncServerId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiSyncServerId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiSyncServerId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiSyncServerId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiUpdatePortalsBody {
            description: ::std::result::Result<
                ::std::option::Option<super::McpPortalsApiUpdatePortalsBodyDescription>,
                ::std::string::String,
            >,
            hostname: ::std::result::Result<
                ::std::option::Option<super::McpPortalsApiUpdatePortalsBodyHostname>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::McpPortalsApiUpdatePortalsBodyName>,
                ::std::string::String,
            >,
            secure_web_gateway:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            servers: ::std::result::Result<
                ::std::vec::Vec<super::McpPortalsApiUpdatePortalsBodyServersItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for McpPortalsApiUpdatePortalsBody {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    hostname: Ok(Default::default()),
                    name: Ok(Default::default()),
                    secure_web_gateway: Ok(Default::default()),
                    servers: Ok(Default::default()),
                }
            }
        }

        impl McpPortalsApiUpdatePortalsBody {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::McpPortalsApiUpdatePortalsBodyDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn hostname<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::McpPortalsApiUpdatePortalsBodyHostname>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.hostname = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostname: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::McpPortalsApiUpdatePortalsBodyName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn secure_web_gateway<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.secure_web_gateway = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secure_web_gateway: {e}")
                });
                self
            }
            pub fn servers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::McpPortalsApiUpdatePortalsBodyServersItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.servers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for servers: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpPortalsApiUpdatePortalsBody>
            for super::McpPortalsApiUpdatePortalsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiUpdatePortalsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    hostname: value.hostname?,
                    name: value.name?,
                    secure_web_gateway: value.secure_web_gateway?,
                    servers: value.servers?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiUpdatePortalsBody>
            for McpPortalsApiUpdatePortalsBody
        {
            fn from(value: super::McpPortalsApiUpdatePortalsBody) -> Self {
                Self {
                    description: Ok(value.description),
                    hostname: Ok(value.hostname),
                    name: Ok(value.name),
                    secure_web_gateway: Ok(value.secure_web_gateway),
                    servers: Ok(value.servers),
                }
            }
        }

    ///`McpPortalsApiUpdatePortalsBodyDescription`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "This is my custom MCP Portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 512
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdatePortalsBodyDescription(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdatePortalsBodyDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdatePortalsBodyDescription> for ::std::string::String {
        fn from(value: McpPortalsApiUpdatePortalsBodyDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdatePortalsBodyDescription {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 512usize {
                return Err("longer than 512 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdatePortalsBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiUpdatePortalsBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiUpdatePortalsBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdatePortalsBodyDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`McpPortalsApiUpdatePortalsBodyHostname`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "exmaple.com"
    ///  ],
    ///  "type": "string",
    ///  "pattern":
    /// "^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])\\.)*
    /// ([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9])$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdatePortalsBodyHostname(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdatePortalsBodyHostname {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdatePortalsBodyHostname> for ::std::string::String {
        fn from(value: McpPortalsApiUpdatePortalsBodyHostname) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdatePortalsBodyHostname {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(
                || {
                    :: regress :: Regex :: new ("^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])\\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9])$") . unwrap ()
                },
            );
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])\\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9])$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdatePortalsBodyHostname {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiUpdatePortalsBodyHostname {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiUpdatePortalsBodyHostname {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdatePortalsBodyHostname {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`McpPortalsApiUpdatePortalsBodyName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "My MCP Portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 350
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdatePortalsBodyName(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdatePortalsBodyName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdatePortalsBodyName> for ::std::string::String {
        fn from(value: McpPortalsApiUpdatePortalsBodyName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdatePortalsBodyName {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 350usize {
                return Err("longer than 350 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdatePortalsBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiUpdatePortalsBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiUpdatePortalsBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdatePortalsBodyName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiUpdatePortalsBodyServersItem {
            default_disabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            on_behalf: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            server_id: ::std::result::Result<
                super::McpPortalsApiUpdatePortalsBodyServersItemServerId,
                ::std::string::String,
            >,
            updated_prompts: ::std::result::Result<
                ::std::vec::Vec<super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem>,
                ::std::string::String,
            >,
            updated_tools: ::std::result::Result<
                ::std::vec::Vec<super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for McpPortalsApiUpdatePortalsBodyServersItem {
            fn default() -> Self {
                Self {
                    default_disabled: Ok(Default::default()),
                    on_behalf: Ok(Default::default()),
                    server_id: Err("no value supplied for server_id".to_string()),
                    updated_prompts: Ok(Default::default()),
                    updated_tools: Ok(Default::default()),
                }
            }
        }

        impl McpPortalsApiUpdatePortalsBodyServersItem {
            pub fn default_disabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.default_disabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for default_disabled: {e}")
                });
                self
            }
            pub fn on_behalf<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.on_behalf = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for on_behalf: {e}"));
                self
            }
            pub fn server_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::McpPortalsApiUpdatePortalsBodyServersItemServerId,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.server_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for server_id: {e}"));
                self
            }
            pub fn updated_prompts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_prompts = value.try_into().map_err(|e| {
                    format!("error converting supplied value for updated_prompts: {e}")
                });
                self
            }
            pub fn updated_tools<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.updated_tools = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_tools: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpPortalsApiUpdatePortalsBodyServersItem>
            for super::McpPortalsApiUpdatePortalsBodyServersItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiUpdatePortalsBodyServersItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    default_disabled: value.default_disabled?,
                    on_behalf: value.on_behalf?,
                    server_id: value.server_id?,
                    updated_prompts: value.updated_prompts?,
                    updated_tools: value.updated_tools?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiUpdatePortalsBodyServersItem>
            for McpPortalsApiUpdatePortalsBodyServersItem
        {
            fn from(value: super::McpPortalsApiUpdatePortalsBodyServersItem) -> Self {
                Self {
                    default_disabled: Ok(value.default_disabled),
                    on_behalf: Ok(value.on_behalf),
                    server_id: Ok(value.server_id),
                    updated_prompts: Ok(value.updated_prompts),
                    updated_tools: Ok(value.updated_tools),
                }
            }
        }

    ///server id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "server id",
    ///  "examples": [
    ///    "my-mcp-server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdatePortalsBodyServersItemServerId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdatePortalsBodyServersItemServerId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdatePortalsBodyServersItemServerId>
        for ::std::string::String
    {
        fn from(value: McpPortalsApiUpdatePortalsBodyServersItemServerId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdatePortalsBodyServersItemServerId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdatePortalsBodyServersItemServerId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdatePortalsBodyServersItemServerId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem {
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem {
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

        impl ::std::convert::TryFrom<McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem>
            for super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiUpdatePortalsBodyServersItemUpdatedPromptsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    enabled: value.enabled?,
                    name: value.name?,
                })
            }
        }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem {
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem {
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

        impl ::std::convert::TryFrom<McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem>
            for super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    enabled: value.enabled?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem>
            for McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem
        {
            fn from(
                value: super::McpPortalsApiUpdatePortalsBodyServersItemUpdatedToolsItem,
            ) -> Self {
                Self {
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    name: Ok(value.name),
                }
            }
        }

    ///portal id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "portal id",
    ///  "examples": [
    ///    "my-mcp-portal"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdatePortalsId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdatePortalsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdatePortalsId> for ::std::string::String {
        fn from(value: McpPortalsApiUpdatePortalsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdatePortalsId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdatePortalsId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiUpdatePortalsId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiUpdatePortalsId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdatePortalsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpPortalsApiUpdateServersBody {
            auth_credentials: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::McpPortalsApiUpdateServersBodyDescription>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::McpPortalsApiUpdateServersBodyName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for McpPortalsApiUpdateServersBody {
            fn default() -> Self {
                Self {
                    auth_credentials: Ok(Default::default()),
                    description: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl McpPortalsApiUpdateServersBody {
            pub fn auth_credentials<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.auth_credentials = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auth_credentials: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::McpPortalsApiUpdateServersBodyDescription>,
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
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::McpPortalsApiUpdateServersBodyName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpPortalsApiUpdateServersBody>
            for super::McpPortalsApiUpdateServersBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpPortalsApiUpdateServersBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    auth_credentials: value.auth_credentials?,
                    description: value.description?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::McpPortalsApiUpdateServersBody>
            for McpPortalsApiUpdateServersBody
        {
            fn from(value: super::McpPortalsApiUpdateServersBody) -> Self {
                Self {
                    auth_credentials: Ok(value.auth_credentials),
                    description: Ok(value.description),
                    name: Ok(value.name),
                }
            }
        }

    ///`McpPortalsApiUpdateServersBodyDescription`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "This is one remote mcp server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 512
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdateServersBodyDescription(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdateServersBodyDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdateServersBodyDescription> for ::std::string::String {
        fn from(value: McpPortalsApiUpdateServersBodyDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdateServersBodyDescription {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 512usize {
                return Err("longer than 512 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdateServersBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiUpdateServersBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiUpdateServersBodyDescription {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdateServersBodyDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`McpPortalsApiUpdateServersBodyName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "My MCP Server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 350
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdateServersBodyName(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdateServersBodyName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdateServersBodyName> for ::std::string::String {
        fn from(value: McpPortalsApiUpdateServersBodyName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdateServersBodyName {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 350usize {
                return Err("longer than 350 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdateServersBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiUpdateServersBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiUpdateServersBodyName {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdateServersBodyName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///server id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "server id",
    ///  "examples": [
    ///    "my-mcp-server"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct McpPortalsApiUpdateServersId(::std::string::String);

    impl ::std::ops::Deref for McpPortalsApiUpdateServersId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<McpPortalsApiUpdateServersId> for ::std::string::String {
        fn from(value: McpPortalsApiUpdateServersId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for McpPortalsApiUpdateServersId {
        type Err = crate::mcp::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for McpPortalsApiUpdateServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for McpPortalsApiUpdateServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for McpPortalsApiUpdateServersId {
        type Error = crate::mcp::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mcp::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for McpPortalsApiUpdateServersId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mcp::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpServerApplication {
            allow_authenticate_via_warp: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasAllowAuthenticateViaWarp>,
                ::std::string::String,
            >,
            allowed_idps: ::std::result::Result<
                ::std::option::Option<super::AccessAllowedIdps>,
                ::std::string::String,
            >,
            auto_redirect_to_identity: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasAutoRedirectToIdentity>,
                ::std::string::String,
            >,
            custom_deny_message: ::std::result::Result<
                ::std::option::Option<super::AccessCustomDenyMessage>,
                ::std::string::String,
            >,
            custom_deny_url: ::std::result::Result<
                ::std::option::Option<super::AccessCustomDenyUrl>,
                ::std::string::String,
            >,
            custom_non_identity_deny_url: ::std::result::Result<
                ::std::option::Option<super::AccessCustomNonIdentityDenyUrl>,
                ::std::string::String,
            >,
            custom_pages: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasCustomPages>,
                ::std::string::String,
            >,
            destinations: ::std::result::Result<
                ::std::option::Option<super::AccessDestinations>,
                ::std::string::String,
            >,
            http_only_cookie_attribute: ::std::result::Result<
                ::std::option::Option<super::AccessHttpOnlyCookieAttribute>,
                ::std::string::String,
            >,
            logo_url: ::std::result::Result<
                ::std::option::Option<super::AccessLogoUrl>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::AccessAppsComponentsSchemasName>,
                ::std::string::String,
            >,
            oauth_configuration: ::std::result::Result<
                ::std::option::Option<super::AccessOauthConfiguration>,
                ::std::string::String,
            >,
            options_preflight_bypass: ::std::result::Result<
                ::std::option::Option<super::AccessOptionsPreflightBypass>,
                ::std::string::String,
            >,
            policies: ::std::result::Result<
                ::std::vec::Vec<super::McpServerApplicationPoliciesItem>,
                ::std::string::String,
            >,
            same_site_cookie_attribute: ::std::result::Result<
                ::std::option::Option<super::AccessSameSiteCookieAttribute>,
                ::std::string::String,
            >,
            scim_config: ::std::result::Result<
                ::std::option::Option<super::AccessScimConfig>,
                ::std::string::String,
            >,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasSessionDuration>,
                ::std::string::String,
            >,
            tags: ::std::result::Result<
                ::std::option::Option<super::AccessTags>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<super::AccessType, ::std::string::String>,
        }

        impl ::std::default::Default for McpServerApplication {
            fn default() -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(Default::default()),
                    allowed_idps: Ok(Default::default()),
                    auto_redirect_to_identity: Ok(Default::default()),
                    custom_deny_message: Ok(Default::default()),
                    custom_deny_url: Ok(Default::default()),
                    custom_non_identity_deny_url: Ok(Default::default()),
                    custom_pages: Ok(Default::default()),
                    destinations: Ok(Default::default()),
                    http_only_cookie_attribute: Ok(Default::default()),
                    logo_url: Ok(Default::default()),
                    name: Ok(Default::default()),
                    oauth_configuration: Ok(Default::default()),
                    options_preflight_bypass: Ok(Default::default()),
                    policies: Ok(Default::default()),
                    same_site_cookie_attribute: Ok(Default::default()),
                    scim_config: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    tags: Ok(Default::default()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl McpServerApplication {
            pub fn allow_authenticate_via_warp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSchemasAllowAuthenticateViaWarp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.allow_authenticate_via_warp = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_authenticate_via_warp: {e}")
                });
                self
            }
            pub fn allowed_idps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessAllowedIdps>>,
                T::Error: ::std::fmt::Display,
            {
                self.allowed_idps = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allowed_idps: {e}"));
                self
            }
            pub fn auto_redirect_to_identity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSchemasAutoRedirectToIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.auto_redirect_to_identity = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auto_redirect_to_identity: {e}")
                });
                self
            }
            pub fn custom_deny_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessCustomDenyMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_deny_message = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_deny_message: {e}")
                });
                self
            }
            pub fn custom_deny_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessCustomDenyUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_deny_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_deny_url: {e}")
                });
                self
            }
            pub fn custom_non_identity_deny_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessCustomNonIdentityDenyUrl>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_non_identity_deny_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_non_identity_deny_url: {e}")
                });
                self
            }
            pub fn custom_pages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessSchemasCustomPages>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_pages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for custom_pages: {e}"));
                self
            }
            pub fn destinations<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessDestinations>>,
                T::Error: ::std::fmt::Display,
            {
                self.destinations = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destinations: {e}"));
                self
            }
            pub fn http_only_cookie_attribute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessHttpOnlyCookieAttribute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.http_only_cookie_attribute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for http_only_cookie_attribute: {e}")
                });
                self
            }
            pub fn logo_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessLogoUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.logo_url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for logo_url: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessAppsComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn oauth_configuration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessOauthConfiguration>>,
                T::Error: ::std::fmt::Display,
            {
                self.oauth_configuration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for oauth_configuration: {e}")
                });
                self
            }
            pub fn options_preflight_bypass<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessOptionsPreflightBypass>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.options_preflight_bypass = value.try_into().map_err(|e| {
                    format!("error converting supplied value for options_preflight_bypass: {e}")
                });
                self
            }
            pub fn policies<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::McpServerApplicationPoliciesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.policies = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for policies: {e}"));
                self
            }
            pub fn same_site_cookie_attribute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSameSiteCookieAttribute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.same_site_cookie_attribute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for same_site_cookie_attribute: {e}")
                });
                self
            }
            pub fn scim_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessScimConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.scim_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for scim_config: {e}"));
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSchemasSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn tags<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessTags>>,
                T::Error: ::std::fmt::Display,
            {
                self.tags = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tags: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AccessType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpServerApplication> for super::McpServerApplication {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpServerApplication,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_authenticate_via_warp: value.allow_authenticate_via_warp?,
                    allowed_idps: value.allowed_idps?,
                    auto_redirect_to_identity: value.auto_redirect_to_identity?,
                    custom_deny_message: value.custom_deny_message?,
                    custom_deny_url: value.custom_deny_url?,
                    custom_non_identity_deny_url: value.custom_non_identity_deny_url?,
                    custom_pages: value.custom_pages?,
                    destinations: value.destinations?,
                    http_only_cookie_attribute: value.http_only_cookie_attribute?,
                    logo_url: value.logo_url?,
                    name: value.name?,
                    oauth_configuration: value.oauth_configuration?,
                    options_preflight_bypass: value.options_preflight_bypass?,
                    policies: value.policies?,
                    same_site_cookie_attribute: value.same_site_cookie_attribute?,
                    scim_config: value.scim_config?,
                    session_duration: value.session_duration?,
                    tags: value.tags?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::McpServerApplication> for McpServerApplication {
            fn from(value: super::McpServerApplication) -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(value.allow_authenticate_via_warp),
                    allowed_idps: Ok(value.allowed_idps),
                    auto_redirect_to_identity: Ok(value.auto_redirect_to_identity),
                    custom_deny_message: Ok(value.custom_deny_message),
                    custom_deny_url: Ok(value.custom_deny_url),
                    custom_non_identity_deny_url: Ok(value.custom_non_identity_deny_url),
                    custom_pages: Ok(value.custom_pages),
                    destinations: Ok(value.destinations),
                    http_only_cookie_attribute: Ok(value.http_only_cookie_attribute),
                    logo_url: Ok(value.logo_url),
                    name: Ok(value.name),
                    oauth_configuration: Ok(value.oauth_configuration),
                    options_preflight_bypass: Ok(value.options_preflight_bypass),
                    policies: Ok(value.policies),
                    same_site_cookie_attribute: Ok(value.same_site_cookie_attribute),
                    scim_config: Ok(value.scim_config),
                    session_duration: Ok(value.session_duration),
                    tags: Ok(value.tags),
                    type_: Ok(value.type_),
                }
            }
        }

    ///`McpServerApplicationPoliciesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/access_app_policy_link"
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "description": "A policy UID to link to this application."
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_schemas-uuid"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "description": "An application-scoped policy JSON. If the
    /// policy does not yet exist, it will be created.",
    ///          "properties": {
    ///            "id": {
    ///              "$ref": "#/components/schemas/access_schemas-uuid"
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_policy_request"
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum McpServerApplicationPoliciesItem {
        Variant0(AccessAppPolicyLink),
        Variant1(AccessSchemasUuid),
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            approval_groups: ::std::option::Option<AccessApprovalGroups>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            approval_required: ::std::option::Option<AccessApprovalRequired>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            connection_rules: ::std::option::Option<AccessConnectionRules>,
            decision: AccessDecision,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            exclude: ::std::option::Option<AccessSchemasExclude>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            id: ::std::option::Option<AccessSchemasUuid>,
            include: AccessSchemasInclude,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            isolation_required: ::std::option::Option<AccessIsolationRequired>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            mfa_config: ::std::option::Option<AccessMfaConfig>,
            name: AccessPolicyComponentsSchemasName,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            precedence: ::std::option::Option<AccessPrecedence>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            purpose_justification_prompt: ::std::option::Option<AccessPurposeJustificationPrompt>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            purpose_justification_required:
                ::std::option::Option<AccessPurposeJustificationRequired>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            require: ::std::option::Option<AccessSchemasRequire>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            session_duration: ::std::option::Option<AccessComponentsSchemasSessionDuration>,
        },
    }

    impl ::std::convert::From<AccessAppPolicyLink> for McpServerApplicationPoliciesItem {
        fn from(value: AccessAppPolicyLink) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<AccessSchemasUuid> for McpServerApplicationPoliciesItem {
        fn from(value: AccessSchemasUuid) -> Self {
            Self::Variant1(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct McpServerPortalApplication {
            allow_authenticate_via_warp: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasAllowAuthenticateViaWarp>,
                ::std::string::String,
            >,
            allowed_idps: ::std::result::Result<
                ::std::option::Option<super::AccessAllowedIdps>,
                ::std::string::String,
            >,
            auto_redirect_to_identity: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasAutoRedirectToIdentity>,
                ::std::string::String,
            >,
            custom_deny_message: ::std::result::Result<
                ::std::option::Option<super::AccessCustomDenyMessage>,
                ::std::string::String,
            >,
            custom_deny_url: ::std::result::Result<
                ::std::option::Option<super::AccessCustomDenyUrl>,
                ::std::string::String,
            >,
            custom_non_identity_deny_url: ::std::result::Result<
                ::std::option::Option<super::AccessCustomNonIdentityDenyUrl>,
                ::std::string::String,
            >,
            custom_pages: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasCustomPages>,
                ::std::string::String,
            >,
            destinations: ::std::result::Result<
                ::std::option::Option<super::AccessDestinations>,
                ::std::string::String,
            >,
            domain: ::std::result::Result<
                ::std::option::Option<super::AccessDomain>,
                ::std::string::String,
            >,
            http_only_cookie_attribute: ::std::result::Result<
                ::std::option::Option<super::AccessHttpOnlyCookieAttribute>,
                ::std::string::String,
            >,
            logo_url: ::std::result::Result<
                ::std::option::Option<super::AccessLogoUrl>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::AccessAppsComponentsSchemasName>,
                ::std::string::String,
            >,
            oauth_configuration: ::std::result::Result<
                ::std::option::Option<super::AccessOauthConfiguration>,
                ::std::string::String,
            >,
            options_preflight_bypass: ::std::result::Result<
                ::std::option::Option<super::AccessOptionsPreflightBypass>,
                ::std::string::String,
            >,
            policies: ::std::result::Result<
                ::std::vec::Vec<super::McpServerPortalApplicationPoliciesItem>,
                ::std::string::String,
            >,
            same_site_cookie_attribute: ::std::result::Result<
                ::std::option::Option<super::AccessSameSiteCookieAttribute>,
                ::std::string::String,
            >,
            scim_config: ::std::result::Result<
                ::std::option::Option<super::AccessScimConfig>,
                ::std::string::String,
            >,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::AccessSchemasSessionDuration>,
                ::std::string::String,
            >,
            tags: ::std::result::Result<
                ::std::option::Option<super::AccessTags>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<super::AccessType, ::std::string::String>,
        }

        impl ::std::default::Default for McpServerPortalApplication {
            fn default() -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(Default::default()),
                    allowed_idps: Ok(Default::default()),
                    auto_redirect_to_identity: Ok(Default::default()),
                    custom_deny_message: Ok(Default::default()),
                    custom_deny_url: Ok(Default::default()),
                    custom_non_identity_deny_url: Ok(Default::default()),
                    custom_pages: Ok(Default::default()),
                    destinations: Ok(Default::default()),
                    domain: Ok(Default::default()),
                    http_only_cookie_attribute: Ok(Default::default()),
                    logo_url: Ok(Default::default()),
                    name: Ok(Default::default()),
                    oauth_configuration: Ok(Default::default()),
                    options_preflight_bypass: Ok(Default::default()),
                    policies: Ok(Default::default()),
                    same_site_cookie_attribute: Ok(Default::default()),
                    scim_config: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    tags: Ok(Default::default()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl McpServerPortalApplication {
            pub fn allow_authenticate_via_warp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSchemasAllowAuthenticateViaWarp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.allow_authenticate_via_warp = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_authenticate_via_warp: {e}")
                });
                self
            }
            pub fn allowed_idps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessAllowedIdps>>,
                T::Error: ::std::fmt::Display,
            {
                self.allowed_idps = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allowed_idps: {e}"));
                self
            }
            pub fn auto_redirect_to_identity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSchemasAutoRedirectToIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.auto_redirect_to_identity = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auto_redirect_to_identity: {e}")
                });
                self
            }
            pub fn custom_deny_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessCustomDenyMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_deny_message = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_deny_message: {e}")
                });
                self
            }
            pub fn custom_deny_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessCustomDenyUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_deny_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_deny_url: {e}")
                });
                self
            }
            pub fn custom_non_identity_deny_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessCustomNonIdentityDenyUrl>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_non_identity_deny_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_non_identity_deny_url: {e}")
                });
                self
            }
            pub fn custom_pages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessSchemasCustomPages>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_pages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for custom_pages: {e}"));
                self
            }
            pub fn destinations<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessDestinations>>,
                T::Error: ::std::fmt::Display,
            {
                self.destinations = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destinations: {e}"));
                self
            }
            pub fn domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessDomain>>,
                T::Error: ::std::fmt::Display,
            {
                self.domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain: {e}"));
                self
            }
            pub fn http_only_cookie_attribute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessHttpOnlyCookieAttribute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.http_only_cookie_attribute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for http_only_cookie_attribute: {e}")
                });
                self
            }
            pub fn logo_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessLogoUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.logo_url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for logo_url: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessAppsComponentsSchemasName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn oauth_configuration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessOauthConfiguration>>,
                T::Error: ::std::fmt::Display,
            {
                self.oauth_configuration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for oauth_configuration: {e}")
                });
                self
            }
            pub fn options_preflight_bypass<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessOptionsPreflightBypass>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.options_preflight_bypass = value.try_into().map_err(|e| {
                    format!("error converting supplied value for options_preflight_bypass: {e}")
                });
                self
            }
            pub fn policies<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::McpServerPortalApplicationPoliciesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.policies = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for policies: {e}"));
                self
            }
            pub fn same_site_cookie_attribute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSameSiteCookieAttribute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.same_site_cookie_attribute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for same_site_cookie_attribute: {e}")
                });
                self
            }
            pub fn scim_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessScimConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.scim_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for scim_config: {e}"));
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::AccessSchemasSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn tags<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AccessTags>>,
                T::Error: ::std::fmt::Display,
            {
                self.tags = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tags: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AccessType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<McpServerPortalApplication> for super::McpServerPortalApplication {
            type Error = super::error::ConversionError;
            fn try_from(
                value: McpServerPortalApplication,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_authenticate_via_warp: value.allow_authenticate_via_warp?,
                    allowed_idps: value.allowed_idps?,
                    auto_redirect_to_identity: value.auto_redirect_to_identity?,
                    custom_deny_message: value.custom_deny_message?,
                    custom_deny_url: value.custom_deny_url?,
                    custom_non_identity_deny_url: value.custom_non_identity_deny_url?,
                    custom_pages: value.custom_pages?,
                    destinations: value.destinations?,
                    domain: value.domain?,
                    http_only_cookie_attribute: value.http_only_cookie_attribute?,
                    logo_url: value.logo_url?,
                    name: value.name?,
                    oauth_configuration: value.oauth_configuration?,
                    options_preflight_bypass: value.options_preflight_bypass?,
                    policies: value.policies?,
                    same_site_cookie_attribute: value.same_site_cookie_attribute?,
                    scim_config: value.scim_config?,
                    session_duration: value.session_duration?,
                    tags: value.tags?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::McpServerPortalApplication> for McpServerPortalApplication {
            fn from(value: super::McpServerPortalApplication) -> Self {
                Self {
                    allow_authenticate_via_warp: Ok(value.allow_authenticate_via_warp),
                    allowed_idps: Ok(value.allowed_idps),
                    auto_redirect_to_identity: Ok(value.auto_redirect_to_identity),
                    custom_deny_message: Ok(value.custom_deny_message),
                    custom_deny_url: Ok(value.custom_deny_url),
                    custom_non_identity_deny_url: Ok(value.custom_non_identity_deny_url),
                    custom_pages: Ok(value.custom_pages),
                    destinations: Ok(value.destinations),
                    domain: Ok(value.domain),
                    http_only_cookie_attribute: Ok(value.http_only_cookie_attribute),
                    logo_url: Ok(value.logo_url),
                    name: Ok(value.name),
                    oauth_configuration: Ok(value.oauth_configuration),
                    options_preflight_bypass: Ok(value.options_preflight_bypass),
                    policies: Ok(value.policies),
                    same_site_cookie_attribute: Ok(value.same_site_cookie_attribute),
                    scim_config: Ok(value.scim_config),
                    session_duration: Ok(value.session_duration),
                    tags: Ok(value.tags),
                    type_: Ok(value.type_),
                }
            }
        }

    ///`McpServerPortalApplicationPoliciesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/access_app_policy_link"
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "description": "A policy UID to link to this application."
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_schemas-uuid"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "description": "An application-scoped policy JSON. If the
    /// policy does not yet exist, it will be created.",
    ///          "properties": {
    ///            "id": {
    ///              "$ref": "#/components/schemas/access_schemas-uuid"
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_policy_request"
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum McpServerPortalApplicationPoliciesItem {
        Variant0(AccessAppPolicyLink),
        Variant1(AccessSchemasUuid),
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            approval_groups: ::std::option::Option<AccessApprovalGroups>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            approval_required: ::std::option::Option<AccessApprovalRequired>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            connection_rules: ::std::option::Option<AccessConnectionRules>,
            decision: AccessDecision,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            exclude: ::std::option::Option<AccessSchemasExclude>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            id: ::std::option::Option<AccessSchemasUuid>,
            include: AccessSchemasInclude,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            isolation_required: ::std::option::Option<AccessIsolationRequired>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            mfa_config: ::std::option::Option<AccessMfaConfig>,
            name: AccessPolicyComponentsSchemasName,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            precedence: ::std::option::Option<AccessPrecedence>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            purpose_justification_prompt: ::std::option::Option<AccessPurposeJustificationPrompt>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            purpose_justification_required:
                ::std::option::Option<AccessPurposeJustificationRequired>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            require: ::std::option::Option<AccessSchemasRequire>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            session_duration: ::std::option::Option<AccessComponentsSchemasSessionDuration>,
        },
    }

    impl ::std::convert::From<AccessAppPolicyLink> for McpServerPortalApplicationPoliciesItem {
        fn from(value: AccessAppPolicyLink) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<AccessSchemasUuid> for McpServerPortalApplicationPoliciesItem {
        fn from(value: AccessSchemasUuid) -> Self {
            Self::Variant1(value)
        }
    }
