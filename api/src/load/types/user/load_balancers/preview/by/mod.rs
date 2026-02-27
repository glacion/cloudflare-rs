use crate::load::types::*;

    ///`LoadBalancingPreviewId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "f1aba936b94213e5b8dca0c0dbf1f9cc"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingPreviewId(pub ::serde_json::Value);

    impl ::std::ops::Deref for LoadBalancingPreviewId {
        type Target = ::serde_json::Value;
        fn deref(&self) -> &::serde_json::Value {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingPreviewId> for ::serde_json::Value {
        fn from(value: LoadBalancingPreviewId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::serde_json::Value> for LoadBalancingPreviewId {
        fn from(value: ::serde_json::Value) -> Self {
            Self(value)
        }
    }
