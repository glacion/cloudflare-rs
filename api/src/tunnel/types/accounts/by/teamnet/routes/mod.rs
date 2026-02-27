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

    ///`TunnelPageNumber`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Page number of paginated results.",
    ///  "type": "number",
    ///  "minimum": 1.0
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelPageNumber(pub f64);

    impl ::std::ops::Deref for TunnelPageNumber {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelPageNumber> for f64 {
        fn from(value: TunnelPageNumber) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for TunnelPageNumber {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelPageNumber {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelPageNumber {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelPageNumber {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelPageNumber {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`TunnelPerPage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Number of results to display.",
    ///  "type": "number",
    ///  "maximum": 1000.0,
    ///  "minimum": 1.0
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelPerPage(pub f64);

    impl ::std::ops::Deref for TunnelPerPage {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelPerPage> for f64 {
        fn from(value: TunnelPerPage) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for TunnelPerPage {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for TunnelPerPage {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelPerPage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for TunnelPerPage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for TunnelPerPage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Optional remark describing the route.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Optional remark describing the route.",
    ///  "examples": [
    ///    "Example comment for this route."
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 100,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct TunnelRouteComment(::std::string::String);

    impl ::std::ops::Deref for TunnelRouteComment {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelRouteComment> for ::std::string::String {
        fn from(value: TunnelRouteComment) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for TunnelRouteComment {
        type Err = crate::tunnel::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for TunnelRouteComment {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for TunnelRouteComment {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for TunnelRouteComment {
        type Error = crate::tunnel::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::tunnel::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for TunnelRouteComment {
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
        pub struct TunnelRouteCreateATunnelRouteBody {
            comment: ::std::result::Result<
                ::std::option::Option<super::TunnelRouteComment>,
                ::std::string::String,
            >,
            network: ::std::result::Result<super::TunnelIpNetwork, ::std::string::String>,
            tunnel_id: ::std::result::Result<super::TunnelTunnelId, ::std::string::String>,
            virtual_network_id: ::std::result::Result<
                ::std::option::Option<super::TunnelVirtualNetworkIdComputedOptional>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for TunnelRouteCreateATunnelRouteBody {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    network: Err("no value supplied for network".to_string()),
                    tunnel_id: Err("no value supplied for tunnel_id".to_string()),
                    virtual_network_id: Ok(Default::default()),
                }
            }
        }

        impl TunnelRouteCreateATunnelRouteBody {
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
                T: ::std::convert::TryInto<super::TunnelIpNetwork>,
                T::Error: ::std::fmt::Display,
            {
                self.network = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for network: {e}"));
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

        impl ::std::convert::TryFrom<TunnelRouteCreateATunnelRouteBody>
            for super::TunnelRouteCreateATunnelRouteBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TunnelRouteCreateATunnelRouteBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    network: value.network?,
                    tunnel_id: value.tunnel_id?,
                    virtual_network_id: value.virtual_network_id?,
                })
            }
        }

        impl ::std::convert::From<super::TunnelRouteCreateATunnelRouteBody>
            for TunnelRouteCreateATunnelRouteBody
        {
            fn from(value: super::TunnelRouteCreateATunnelRouteBody) -> Self {
                Self {
                    comment: Ok(value.comment),
                    network: Ok(value.network),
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

    ///The types of tunnels to filter by, separated by commas.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The types of tunnels to filter by, separated by
    /// commas.",
    ///  "examples": [
    ///    "cfd_tunnel,warp_connector"
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/tunnel_tunnel_type"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct TunnelTunnelTypes(pub ::std::vec::Vec<TunnelTunnelType>);

    impl ::std::ops::Deref for TunnelTunnelTypes {
        type Target = ::std::vec::Vec<TunnelTunnelType>;
        fn deref(&self) -> &::std::vec::Vec<TunnelTunnelType> {
            &self.0
        }
    }

    impl ::std::convert::From<TunnelTunnelTypes> for ::std::vec::Vec<TunnelTunnelType> {
        fn from(value: TunnelTunnelTypes) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<TunnelTunnelType>> for TunnelTunnelTypes {
        fn from(value: ::std::vec::Vec<TunnelTunnelType>) -> Self {
            Self(value)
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
