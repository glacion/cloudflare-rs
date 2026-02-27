use crate::init::types::*;

    ///`InitNewSsoConnectorBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "email_domain"
    ///  ],
    ///  "properties": {
    ///    "begin_verification": {
    ///      "description": "Begin the verification process after creation",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-stainless-terraform-configurability": "computed_optional"
    ///    },
    ///    "email_domain": {
    ///      "description": "Email domain of the new SSO connector",
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "use_fedramp_language": {
    ///      "$ref": "#/components/schemas/iam_use_fedramp_language"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InitNewSsoConnectorBody {
        ///Begin the verification process after creation
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub begin_verification: ::std::option::Option<bool>,
        ///Email domain of the new SSO connector
        pub email_domain: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub use_fedramp_language: ::std::option::Option<IamUseFedrampLanguage>,
    }

    impl InitNewSsoConnectorBody {
        pub fn builder() -> crate::init::builder::InitNewSsoConnectorBody {
            Default::default()
        }
    }
