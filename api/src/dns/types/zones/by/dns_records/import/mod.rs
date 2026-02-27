use crate::dns::types::*;

    ///`DnsRecordsForAZoneImportDnsRecordsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "file"
    ///  ],
    ///  "properties": {
    ///    "file": {
    ///      "description": "BIND config to import.\n\n**Tip:** When using cURL,
    /// a file can be uploaded using `--form 'file=@bind_config.txt'`.\n",
    ///      "examples": [
    ///        "www.example.com. 300 IN  A 127.0.0.1"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "proxied": {
    ///      "description": "Whether or not proxiable records should receive the
    /// performance and security benefits of Cloudflare.\n\nThe value should be
    /// either `true` or `false`.",
    ///      "examples": [
    ///        "true"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsRecordsForAZoneImportDnsRecordsBody {
        ///BIND config to import.
        ///
        ///**Tip:** When using cURL, a file can be uploaded using `--form
        /// 'file=@bind_config.txt'`.
        pub file: ::std::string::String,
        ///Whether or not proxiable records should receive the performance and
        /// security benefits of Cloudflare.
        ///
        ///The value should be either `true` or `false`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<::std::string::String>,
    }

    impl DnsRecordsForAZoneImportDnsRecordsBody {
        pub fn builder() -> crate::dns::builder::DnsRecordsForAZoneImportDnsRecordsBody {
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
