use crate::core::types::*;

    ///`AnalyzeCertificateAnalyzeCertificateBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "bundle_method": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_bundle_method"
    ///    },
    ///    "certificate": {
    ///      "$ref":
    /// "#/components/schemas/tls-certificates-and-hostnames_certificate"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AnalyzeCertificateAnalyzeCertificateBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bundle_method: ::std::option::Option<TlsCertificatesAndHostnamesBundleMethod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub certificate: ::std::option::Option<TlsCertificatesAndHostnamesCertificate>,
    }

    impl ::std::default::Default for AnalyzeCertificateAnalyzeCertificateBody {
        fn default() -> Self {
            Self {
                bundle_method: Default::default(),
                certificate: Default::default(),
            }
        }
    }

    impl AnalyzeCertificateAnalyzeCertificateBody {
        pub fn builder() -> crate::core::builder::AnalyzeCertificateAnalyzeCertificateBody {
            Default::default()
        }
    }
