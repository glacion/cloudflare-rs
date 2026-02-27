use crate::ai::types::*;

    ///`AiSearchCreateTokensBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "cf_api_id",
    ///    "cf_api_key",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "cf_api_id": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "cf_api_key": {
    ///      "writeOnly": true,
    ///      "type": "string",
    ///      "x-sensitive": true
    ///    },
    ///    "legacy": {
    ///      "readOnly": true,
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateTokensBody {
        pub cf_api_id: ::std::string::String,
        pub cf_api_key: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub legacy: ::std::option::Option<bool>,
        pub name: ::std::string::String,
    }

    impl AiSearchCreateTokensBody {
        pub fn builder() -> crate::ai::builder::AiSearchCreateTokensBody {
            Default::default()
        }
    }
