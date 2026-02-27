use crate::dnssec::types::*;

    ///`DnssecEditDnssecStatusBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "dnssec_multi_signer": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_multi_signer"
    ///    },
    ///    "dnssec_presigned": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_presigned"
    ///    },
    ///    "dnssec_use_nsec3": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_use_nsec3"
    ///    },
    ///    "status": {
    ///      "description": "Status of DNSSEC, based on user-desired state and
    /// presence of necessary records.",
    ///      "examples": [
    ///        "active"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "active",
    ///        "disabled"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecEditDnssecStatusBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_multi_signer: ::std::option::Option<DnssecDnssecMultiSigner>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_presigned: ::std::option::Option<DnssecDnssecPresigned>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_use_nsec3: ::std::option::Option<DnssecDnssecUseNsec3>,
        ///Status of DNSSEC, based on user-desired state and presence of
        /// necessary records.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<DnssecEditDnssecStatusBodyStatus>,
    }

    impl ::std::default::Default for DnssecEditDnssecStatusBody {
        fn default() -> Self {
            Self {
                dnssec_multi_signer: Default::default(),
                dnssec_presigned: Default::default(),
                dnssec_use_nsec3: Default::default(),
                status: Default::default(),
            }
        }
    }

    impl DnssecEditDnssecStatusBody {
        pub fn builder() -> crate::dnssec::builder::DnssecEditDnssecStatusBody {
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
    pub struct DnssecIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnssecIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecIdentifier> for ::std::string::String {
        fn from(value: DnssecIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnssecIdentifier {
        type Err = crate::dnssec::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dnssec::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecIdentifier {
        type Error = crate::dnssec::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dnssec::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnssecIdentifier {
        type Error = crate::dnssec::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dnssec::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnssecIdentifier {
        type Error = crate::dnssec::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dnssec::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnssecIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dnssec::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
