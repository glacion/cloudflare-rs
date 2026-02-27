use crate::accounts::types::*;

    ///`AccountsBatchMoveAccountsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "account_ids",
    ///    "destination_organization_id"
    ///  ],
    ///  "properties": {
    ///    "account_ids": {
    ///      "description": "Move these accounts to the destination
    /// organization.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "destination_organization_id": {
    ///      "description": "Move accounts to this organization ID.",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AccountsBatchMoveAccountsBody {
        ///Move these accounts to the destination organization.
        pub account_ids: ::std::vec::Vec<::std::string::String>,
        ///Move accounts to this organization ID.
        pub destination_organization_id: ::std::string::String,
    }

    impl AccountsBatchMoveAccountsBody {
        pub fn builder() -> crate::accounts::builder::AccountsBatchMoveAccountsBody {
            Default::default()
        }
    }
