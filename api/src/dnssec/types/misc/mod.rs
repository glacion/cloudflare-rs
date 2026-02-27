use crate::dnssec::types::*;

    ///Algorithm key code.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Algorithm key code.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "13"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecAlgorithm(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecAlgorithm {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecAlgorithm> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecAlgorithm) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecAlgorithm {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnssecApiResponseCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "$ref": "#/components/schemas/dnssec_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dnssec_messages"
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        true
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecApiResponseCommon {
        pub errors: DnssecMessages,
        pub messages: DnssecMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecApiResponseCommon {
        pub fn builder() -> crate::dnssec::builder::DnssecApiResponseCommon {
            Default::default()
        }
    }

    ///`DnssecApiResponseCommonFailure`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "result",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "examples": [
    ///        [
    ///          {
    ///            "code": 7003,
    ///            "message": "No route for the URI"
    ///          }
    ///        ]
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dnssec_messages"
    ///        }
    ///      ],
    ///      "minLength": 1
    ///    },
    ///    "messages": {
    ///      "examples": [
    ///        []
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dnssec_messages"
    ///        }
    ///      ]
    ///    },
    ///    "result": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        null
    ///      ]
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        false
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DnssecApiResponseCommonFailureErrorsItem>,
        pub messages: DnssecMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecApiResponseCommonFailure {
        pub fn builder() -> crate::dnssec::builder::DnssecApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DnssecApiResponseCommonFailureErrorsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "documentation_url": {
    ///      "type": "string"
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    },
    ///    "source": {
    ///      "type": "object",
    ///      "properties": {
    ///        "pointer": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnssecApiResponseCommonFailureErrorsItemSource>,
    }

    impl DnssecApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dnssec::builder::DnssecApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DnssecApiResponseCommonFailureErrorsItemSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pointer": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnssecApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnssecApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dnssec::builder::DnssecApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DnssecApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dnssec_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecApiResponseSingle(pub DnssecApiResponseCommon);

    impl ::std::ops::Deref for DnssecApiResponseSingle {
        type Target = DnssecApiResponseCommon;
        fn deref(&self) -> &DnssecApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecApiResponseSingle> for DnssecApiResponseCommon {
        fn from(value: DnssecApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DnssecApiResponseCommon> for DnssecApiResponseSingle {
        fn from(value: DnssecApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`DnssecDeleteDnssecResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dnssec_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "examples": [
    ///            ""
    ///          ],
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecDeleteDnssecResponseSingle {
        pub errors: DnssecMessages,
        pub messages: DnssecMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<::std::string::String>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecDeleteDnssecResponseSingle {
        pub fn builder() -> crate::dnssec::builder::DnssecDeleteDnssecResponseSingle {
            Default::default()
        }
    }

    ///Digest hash.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Digest hash.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "48E939042E82C22542CB377B580DFDC52A361CEFDC72E7F9107E2B6BD9306A45"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDigest(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDigest {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDigest> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDigest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDigest {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///Type of digest algorithm.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Type of digest algorithm.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "SHA256"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDigestAlgorithm(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDigestAlgorithm {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDigestAlgorithm> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDigestAlgorithm) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDigestAlgorithm {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///Coded type for digest algorithm.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Coded type for digest algorithm.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDigestType(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDigestType {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDigestType> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDigestType) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDigestType {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnssecDnssec`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "algorithm": {
    ///      "$ref": "#/components/schemas/dnssec_algorithm"
    ///    },
    ///    "digest": {
    ///      "$ref": "#/components/schemas/dnssec_digest"
    ///    },
    ///    "digest_algorithm": {
    ///      "$ref": "#/components/schemas/dnssec_digest_algorithm"
    ///    },
    ///    "digest_type": {
    ///      "$ref": "#/components/schemas/dnssec_digest_type"
    ///    },
    ///    "dnssec_multi_signer": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_multi_signer"
    ///    },
    ///    "dnssec_presigned": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_presigned"
    ///    },
    ///    "dnssec_use_nsec3": {
    ///      "$ref": "#/components/schemas/dnssec_dnssec_use_nsec3"
    ///    },
    ///    "ds": {
    ///      "$ref": "#/components/schemas/dnssec_ds"
    ///    },
    ///    "flags": {
    ///      "$ref": "#/components/schemas/dnssec_flags"
    ///    },
    ///    "key_tag": {
    ///      "$ref": "#/components/schemas/dnssec_key_tag"
    ///    },
    ///    "key_type": {
    ///      "$ref": "#/components/schemas/dnssec_key_type"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/dnssec_modified_on"
    ///    },
    ///    "public_key": {
    ///      "$ref": "#/components/schemas/dnssec_public_key"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/dnssec_status"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecDnssec {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub algorithm: ::std::option::Option<DnssecAlgorithm>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest: ::std::option::Option<DnssecDigest>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_algorithm: ::std::option::Option<DnssecDigestAlgorithm>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest_type: ::std::option::Option<DnssecDigestType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_multi_signer: ::std::option::Option<DnssecDnssecMultiSigner>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_presigned: ::std::option::Option<DnssecDnssecPresigned>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dnssec_use_nsec3: ::std::option::Option<DnssecDnssecUseNsec3>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ds: ::std::option::Option<DnssecDs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flags: ::std::option::Option<DnssecFlags>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_tag: ::std::option::Option<DnssecKeyTag>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key_type: ::std::option::Option<DnssecKeyType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<DnssecModifiedOn>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<DnssecPublicKey>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<DnssecStatus>,
    }

    impl ::std::default::Default for DnssecDnssec {
        fn default() -> Self {
            Self {
                algorithm: Default::default(),
                digest: Default::default(),
                digest_algorithm: Default::default(),
                digest_type: Default::default(),
                dnssec_multi_signer: Default::default(),
                dnssec_presigned: Default::default(),
                dnssec_use_nsec3: Default::default(),
                ds: Default::default(),
                flags: Default::default(),
                key_tag: Default::default(),
                key_type: Default::default(),
                modified_on: Default::default(),
                public_key: Default::default(),
                status: Default::default(),
            }
        }
    }

    impl DnssecDnssec {
        pub fn builder() -> crate::dnssec::builder::DnssecDnssec {
            Default::default()
        }
    }

    ///If true, multi-signer DNSSEC is enabled on the zone, allowing multiple
    ///providers to serve a DNSSEC-signed zone at the same time.
    ///This is required for DNSKEY records (except those automatically
    ///generated by Cloudflare) to be added to the zone.
    ///
    ///See [Multi-signer DNSSEC](https://developers.cloudflare.com/dns/dnssec/multi-signer-dnssec/) for details.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If true, multi-signer DNSSEC is enabled on the zone, allowing multiple\nproviders to serve a DNSSEC-signed zone at the same time.\nThis is required for DNSKEY records (except those automatically\ngenerated by Cloudflare) to be added to the zone.\n\nSee [Multi-signer DNSSEC](https://developers.cloudflare.com/dns/dnssec/multi-signer-dnssec/) for details.",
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
    pub struct DnssecDnssecMultiSigner(pub bool);

    impl ::std::ops::Deref for DnssecDnssecMultiSigner {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDnssecMultiSigner> for bool {
        fn from(value: DnssecDnssecMultiSigner) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnssecDnssecMultiSigner {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnssecDnssecMultiSigner {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecDnssecMultiSigner {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnssecDnssecMultiSigner {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnssecDnssecMultiSigner {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If true, allows Cloudflare to transfer in a DNSSEC-signed zone
    ///including signatures from an external provider, without requiring
    ///Cloudflare to sign any records on the fly.
    ///
    ///Note that this feature has some limitations.
    ///See [Cloudflare as Secondary](https://developers.cloudflare.com/dns/zone-setups/zone-transfers/cloudflare-as-secondary/setup/#dnssec) for details.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If true, allows Cloudflare to transfer in a DNSSEC-signed zone\nincluding signatures from an external provider, without requiring\nCloudflare to sign any records on the fly.\n\nNote that this feature has some limitations.\nSee [Cloudflare as Secondary](https://developers.cloudflare.com/dns/zone-setups/zone-transfers/cloudflare-as-secondary/setup/#dnssec) for details.",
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
    pub struct DnssecDnssecPresigned(pub bool);

    impl ::std::ops::Deref for DnssecDnssecPresigned {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDnssecPresigned> for bool {
        fn from(value: DnssecDnssecPresigned) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnssecDnssecPresigned {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnssecDnssecPresigned {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecDnssecPresigned {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnssecDnssecPresigned {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnssecDnssecPresigned {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`DnssecDnssecResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dnssec_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/dnssec_dnssec"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecDnssecResponseSingle {
        pub errors: DnssecMessages,
        pub messages: DnssecMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<DnssecDnssec>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DnssecDnssecResponseSingle {
        pub fn builder() -> crate::dnssec::builder::DnssecDnssecResponseSingle {
            Default::default()
        }
    }

    ///If true, enables the use of NSEC3 together with DNSSEC on the zone.
    ///Combined with setting dnssec_presigned to true, this enables the use of
    ///NSEC3 records when transferring in from an external provider.
    ///If dnssec_presigned is instead set to false (default), NSEC3 records
    /// will be generated and signed at request time.
    ///
    ///See [DNSSEC with NSEC3](https://developers.cloudflare.com/dns/dnssec/enable-nsec3/) for details.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If true, enables the use of NSEC3 together with DNSSEC on the zone.\nCombined with setting dnssec_presigned to true, this enables the use of\nNSEC3 records when transferring in from an external provider.\nIf dnssec_presigned is instead set to false (default), NSEC3 records will be\ngenerated and signed at request time.\n\nSee [DNSSEC with NSEC3](https://developers.cloudflare.com/dns/dnssec/enable-nsec3/) for details.",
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
    pub struct DnssecDnssecUseNsec3(pub bool);

    impl ::std::ops::Deref for DnssecDnssecUseNsec3 {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDnssecUseNsec3> for bool {
        fn from(value: DnssecDnssecUseNsec3) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for DnssecDnssecUseNsec3 {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for DnssecDnssecUseNsec3 {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnssecDnssecUseNsec3 {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for DnssecDnssecUseNsec3 {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for DnssecDnssecUseNsec3 {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Full DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Full DS record.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "example.com. 3600 IN DS 16953 13 2
    /// 48E939042E82C22542CB377B580DFDC52A361CEFDC72E7F9107E2B6BD9306A45"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecDs(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecDs {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecDs> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecDs) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecDs {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///Flag for DNSSEC record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Flag for DNSSEC record.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    257
    ///  ],
    ///  "type": [
    ///    "number",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecFlags(pub ::std::option::Option<f64>);

    impl ::std::ops::Deref for DnssecFlags {
        type Target = ::std::option::Option<f64>;
        fn deref(&self) -> &::std::option::Option<f64> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecFlags> for ::std::option::Option<f64> {
        fn from(value: DnssecFlags) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<f64>> for DnssecFlags {
        fn from(value: ::std::option::Option<f64>) -> Self {
            Self(value)
        }
    }

    ///Code for key tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Code for key tag.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    42
    ///  ],
    ///  "type": [
    ///    "number",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecKeyTag(pub ::std::option::Option<f64>);

    impl ::std::ops::Deref for DnssecKeyTag {
        type Target = ::std::option::Option<f64>;
        fn deref(&self) -> &::std::option::Option<f64> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecKeyTag> for ::std::option::Option<f64> {
        fn from(value: DnssecKeyTag) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<f64>> for DnssecKeyTag {
        fn from(value: ::std::option::Option<f64>) -> Self {
            Self(value)
        }
    }

    ///Algorithm key type.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Algorithm key type.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "ECDSAP256SHA256"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecKeyType(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecKeyType {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecKeyType> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecKeyType) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecKeyType {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`DnssecMessages`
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
    pub struct DnssecMessages(pub ::std::vec::Vec<DnssecMessagesItem>);

    impl ::std::ops::Deref for DnssecMessages {
        type Target = ::std::vec::Vec<DnssecMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DnssecMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecMessages> for ::std::vec::Vec<DnssecMessagesItem> {
        fn from(value: DnssecMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DnssecMessagesItem>> for DnssecMessages {
        fn from(value: ::std::vec::Vec<DnssecMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DnssecMessagesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "documentation_url": {
    ///      "type": "string"
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    },
    ///    "source": {
    ///      "type": "object",
    ///      "properties": {
    ///        "pointer": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DnssecMessagesItemSource>,
    }

    impl DnssecMessagesItem {
        pub fn builder() -> crate::dnssec::builder::DnssecMessagesItem {
            Default::default()
        }
    }

    ///`DnssecMessagesItemSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pointer": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnssecMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DnssecMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DnssecMessagesItemSource {
        pub fn builder() -> crate::dnssec::builder::DnssecMessagesItemSource {
            Default::default()
        }
    }

    ///When DNSSEC was last modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When DNSSEC was last modified.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2014-01-01T05:20:00Z"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecModifiedOn(
        pub ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    );

    impl ::std::ops::Deref for DnssecModifiedOn {
        type Target = ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>;
        fn deref(&self) -> &::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecModifiedOn>
        for ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>
    {
        fn from(value: DnssecModifiedOn) -> Self {
            value.0
        }
    }

    ///Public key for DS record.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Public key for DS record.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "oXiGYrSTO+LSCJ3mohc8EP+CzF9KxBj8/ydXJ22pKuZP3VAC3/Md/
    /// k7xZfz470CoRyZJ6gV6vml07IC3d8xqhA=="
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DnssecPublicKey(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for DnssecPublicKey {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<DnssecPublicKey> for ::std::option::Option<::std::string::String> {
        fn from(value: DnssecPublicKey) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<::std::string::String>> for DnssecPublicKey {
        fn from(value: ::std::option::Option<::std::string::String>) -> Self {
            Self(value)
        }
    }
