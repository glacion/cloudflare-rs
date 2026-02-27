use crate::kick::types::*;

    ///`KickPartcipantsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "custom_participant_ids",
    ///    "participant_ids"
    ///  ],
    ///  "properties": {
    ///    "custom_participant_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "participant_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct KickPartcipantsBody {
        pub custom_participant_ids: ::std::vec::Vec<::std::string::String>,
        pub participant_ids: ::std::vec::Vec<::std::string::String>,
    }

    impl KickPartcipantsBody {
        pub fn builder() -> crate::kick::builder::KickPartcipantsBody {
            Default::default()
        }
    }
