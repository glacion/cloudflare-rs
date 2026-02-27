use crate::dns::types::*;

    ///`DnsRecordsDnsRequestReviewScanObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "accepts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/dns-records_dns-record-scan-batch-accept"
    ///      }
    ///    },
    ///    "rejects": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/dns-records_dns-record-scan-batch-reject"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsDnsRequestReviewScanObject {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub accepts: ::std::vec::Vec<DnsRecordsDnsRecordScanBatchAccept>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub rejects: ::std::vec::Vec<DnsRecordsDnsRecordScanBatchReject>,
    }

    impl ::std::default::Default for DnsRecordsDnsRequestReviewScanObject {
        fn default() -> Self {
            Self {
                accepts: Default::default(),
                rejects: Default::default(),
            }
        }
    }

    impl DnsRecordsDnsRequestReviewScanObject {
        pub fn builder() -> crate::dns::builder::DnsRecordsDnsRequestReviewScanObject {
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
