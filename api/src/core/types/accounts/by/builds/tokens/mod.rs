use crate::core::types::*;

    ///`BuildsCreateBuildTokenRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "build_token_name",
    ///    "build_token_secret",
    ///    "cloudflare_token_id"
    ///  ],
    ///  "properties": {
    ///    "build_token_name": {
    ///      "examples": [
    ///        "My Build Token"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "build_token_secret": {
    ///      "examples": [
    ///        "super-secret-token"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "cloudflare_token_id": {
    ///      "examples": [
    ///        "cf-token-123"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BuildsCreateBuildTokenRequest {
        pub build_token_name: ::std::string::String,
        pub build_token_secret: ::std::string::String,
        pub cloudflare_token_id: ::std::string::String,
    }

    impl BuildsCreateBuildTokenRequest {
        pub fn builder() -> crate::core::builder::BuildsCreateBuildTokenRequest {
            Default::default()
        }
    }
