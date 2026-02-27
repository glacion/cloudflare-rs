use crate::core::types::*;

    ///`CreateAppBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateAppBody {
        pub name: ::std::string::String,
    }

    impl CreateAppBody {
        pub fn builder() -> crate::core::builder::CreateAppBody {
            Default::default()
        }
    }
