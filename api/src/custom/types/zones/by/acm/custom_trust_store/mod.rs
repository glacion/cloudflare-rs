use crate::custom::types::*;

    ///`CustomOriginTrustStoreCreateBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "certificate"
    ///  ],
    ///  "properties": {
    ///    "certificate": {
    ///      "$ref":
    /// "#/components/schemas/
    /// tls-certificates-and-hostnames_components-schemas-certificate"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CustomOriginTrustStoreCreateBody {
        pub certificate: TlsCertificatesAndHostnamesComponentsSchemasCertificate,
    }

    impl CustomOriginTrustStoreCreateBody {
        pub fn builder() -> crate::custom::builder::CustomOriginTrustStoreCreateBody {
            Default::default()
        }
    }
