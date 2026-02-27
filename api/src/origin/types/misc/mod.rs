use crate::origin::types::*;

    ///`OriginDatabase`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Origin Database",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/hyperdrive_internet-origin"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/hyperdrive_over-access-origin"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum OriginDatabase {
        InternetOrigin(HyperdriveInternetOrigin),
        OverAccessOrigin(HyperdriveOverAccessOrigin),
    }

    impl ::std::convert::From<HyperdriveInternetOrigin> for OriginDatabase {
        fn from(value: HyperdriveInternetOrigin) -> Self {
            Self::InternetOrigin(value)
        }
    }

    impl ::std::convert::From<HyperdriveOverAccessOrigin> for OriginDatabase {
        fn from(value: HyperdriveOverAccessOrigin) -> Self {
            Self::OverAccessOrigin(value)
        }
    }
