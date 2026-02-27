use crate::dns::types::*;

    impl ::std::convert::From<DnsRecordsDnsRecordBatchPost> for DnsRecordsDnsRecordPost {
        fn from(value: DnsRecordsDnsRecordBatchPost) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnsRecordsDnsRecordPost> for DnsRecordsDnsRecordBatchPost {
        fn from(value: DnsRecordsDnsRecordPost) -> Self {
            Self(value)
        }
    }

    ///`DnsRecordsDnsRecordPost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-without-data"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dns-records_dns-record-with-data"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRecordPost {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<DnsRecordsDnsRecordWithoutData>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<DnsRecordsDnsRecordWithData>,
    }

    impl ::std::default::Default for DnsRecordsDnsRecordPost {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRecordPost {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRecordPost {
            Default::default()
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
    pub struct DnsRecordsIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsRecordsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsIdentifier> for ::std::string::String {
        fn from(value: DnsRecordsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsRecordsIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsRecordsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsRecordsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsRecordsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsRecordsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DnsRecordsPage`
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
    pub struct DnsRecordsPage(pub f64);

    impl ::std::ops::Deref for DnsRecordsPage {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsPage> for f64 {
        fn from(value: DnsRecordsPage) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsRecordsPage {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsRecordsPage {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsRecordsPage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsRecordsPage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsRecordsPage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnsRecordsPerPage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Number of DNS records per page.",
    ///  "examples": [
    ///    5
    ///  ],
    ///  "type": "number",
    ///  "maximum": 5000000.0,
    ///  "minimum": 1.0
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnsRecordsPerPage(pub f64);

    impl ::std::ops::Deref for DnsRecordsPerPage {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsPerPage> for f64 {
        fn from(value: DnsRecordsPerPage) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for DnsRecordsPerPage {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsRecordsPerPage {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsRecordsPerPage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsRecordsPerPage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsRecordsPerPage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether the record is receiving the performance and security benefits of
    /// Cloudflare.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the record is receiving the performance and
    /// security benefits of Cloudflare.",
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
    pub struct DnsRecordsProxied(pub bool);

    impl ::std::ops::Deref for DnsRecordsProxied {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnsRecordsProxied> for bool {
        fn from(value: DnsRecordsProxied) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnsRecordsProxied {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnsRecordsProxied {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsRecordsProxied {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnsRecordsProxied {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnsRecordsProxied {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

mod batch;
mod export;
mod import;
mod scan;
mod usage;

pub use batch::*;
pub use export::*;
pub use import::*;
pub use scan::*;
pub use usage::*;
