use crate::custom::types::*;

    ///`CustomSslForAZoneCreateSslConfigurationBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "certificate",
    ///    "private_key"
    ///  ],
    ///  "properties": {
    ///    "bundle_method": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_bundle_method"
    ///    },
    ///    "certificate": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_certificate"
    ///    },
    ///    "deploy": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_deploy"
    ///    },
    ///    "geo_restrictions": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_geo_restrictions"
    ///    },
    ///    "policy": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_policy"
    ///    },
    ///    "private_key": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_private_key"
    ///    },
    ///    "type": {
    ///      "$ref": "#/components/schemas/tls-certificates-and-hostnames_type"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomSslForAZoneCreateSslConfigurationBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bundle_method: ::std::option::Option<TlsCertificatesAndHostnamesBundleMethod>,
        pub certificate: TlsCertificatesAndHostnamesCertificate,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub deploy: ::std::option::Option<TlsCertificatesAndHostnamesDeploy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub geo_restrictions: ::std::option::Option<TlsCertificatesAndHostnamesGeoRestrictions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub policy: ::std::option::Option<TlsCertificatesAndHostnamesPolicy>,
        pub private_key: TlsCertificatesAndHostnamesPrivateKey,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<TlsCertificatesAndHostnamesType>,
    }

    impl CustomSslForAZoneCreateSslConfigurationBody {
        pub fn builder() -> crate::custom::builder::CustomSslForAZoneCreateSslConfigurationBody {
            Default::default()
        }
    }
