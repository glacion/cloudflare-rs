use crate::dns::types::*;

    ///`DnsRecordsDnsRequestBatchObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "deletes": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/dns-records_dns-record-batch-delete"
    ///      }
    ///    },
    ///    "patches": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-batch-patch"
    ///      }
    ///    },
    ///    "posts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-batch-post"
    ///      }
    ///    },
    ///    "puts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dns-records_dns-record-batch-put"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRequestBatchObject {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub deletes: ::std::vec::Vec<DnsRecordsDnsRecordBatchDelete>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub patches: ::std::vec::Vec<DnsRecordsDnsRecordBatchPatch>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub posts: ::std::vec::Vec<DnsRecordsDnsRecordBatchPost>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub puts: ::std::vec::Vec<DnsRecordsDnsRecordBatchPut>,
    }

    impl ::std::default::Default for DnsRecordsDnsRequestBatchObject {
        fn default() -> Self {
            Self {
                deletes: Default::default(),
                patches: Default::default(),
                posts: Default::default(),
                puts: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRequestBatchObject {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRequestBatchObject {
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
