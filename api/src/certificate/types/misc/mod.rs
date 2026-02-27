use crate::certificate::types::*;

    ///`CertificatePacksOrderAdvancedCertificateManagerCertificatePackBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "certificate_authority",
    ///    "hosts",
    ///    "type",
    ///    "validation_method",
    ///    "validity_days"
    ///  ],
    ///  "properties": {
    ///    "certificate_authority": {
    ///      "$ref":
    /// "#/components/schemas/
    /// tls-certificates-and-hostnames_schemas-certificate_authority"
    ///    },
    ///    "cloudflare_branding": {
    ///      "$ref":
    /// "#/components/schemas/
    /// tls-certificates-and-hostnames_cloudflare_branding"
    ///    },
    ///    "hosts": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_schemas-hosts"
    ///    },
    ///    "type": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_advanced_type"
    ///    },
    ///    "validation_method": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_validation_method"
    ///    },
    ///    "validity_days": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_validity_days"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CertificatePacksOrderAdvancedCertificateManagerCertificatePackBody {
        pub certificate_authority: TlsCertificatesAndHostnamesSchemasCertificateAuthority,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cloudflare_branding:
            ::std::option::Option<TlsCertificatesAndHostnamesCloudflareBranding>,
        pub hosts: TlsCertificatesAndHostnamesSchemasHosts,
        #[serde(rename = "type")]
        pub type_: TlsCertificatesAndHostnamesAdvancedType,
        pub validation_method: TlsCertificatesAndHostnamesValidationMethod,
        pub validity_days: TlsCertificatesAndHostnamesValidityDays,
    }

    impl CertificatePacksOrderAdvancedCertificateManagerCertificatePackBody {
        pub fn builder(
        ) -> crate::certificate::builder::CertificatePacksOrderAdvancedCertificateManagerCertificatePackBody {
            Default::default()
        }
    }

    ///`CertificatePacksRestartValidationForAdvancedCertificateManagerCertificatePackBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "cloudflare_branding": {
    ///      "$ref":
    /// "#/components/schemas/
    /// tls-certificates-and-hostnames_cloudflare_branding"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CertificatePacksRestartValidationForAdvancedCertificateManagerCertificatePackBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cloudflare_branding:
            ::std::option::Option<TlsCertificatesAndHostnamesCloudflareBranding>,
    }

    impl CertificatePacksRestartValidationForAdvancedCertificateManagerCertificatePackBody {
        pub fn builder () -> builder :: CertificatePacksRestartValidationForAdvancedCertificateManagerCertificatePackBody{
            Default::default()
        }
    }
