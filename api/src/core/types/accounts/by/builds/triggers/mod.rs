use crate::core::types::*;

    ///`BuildsCreateTriggerRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "branch_excludes",
    ///    "branch_includes",
    ///    "build_command",
    ///    "build_token_uuid",
    ///    "deploy_command",
    ///    "external_script_id",
    ///    "path_excludes",
    ///    "path_includes",
    ///    "repo_connection_uuid",
    ///    "root_directory",
    ///    "trigger_name"
    ///  ],
    ///  "properties": {
    ///    "branch_excludes": {
    ///      "examples": [
    ///        []
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "branch_includes": {
    ///      "examples": [
    ///        [
    ///          "main"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "build_caching_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "build_command": {
    ///      "examples": [
    ///        "npm run build"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "build_token_uuid": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "deploy_command": {
    ///      "examples": [
    ///        "npx wrangler deploy"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "external_script_id": {
    ///      "examples": [
    ///        "my-worker"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "path_excludes": {
    ///      "examples": [
    ///        [
    ///          "*.md"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "path_includes": {
    ///      "examples": [
    ///        [
    ///          "*"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "repo_connection_uuid": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "root_directory": {
    ///      "examples": [
    ///        "/"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "trigger_name": {
    ///      "examples": [
    ///        "Production Deploy"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BuildsCreateTriggerRequest {
        pub branch_excludes: ::std::vec::Vec<::std::string::String>,
        pub branch_includes: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub build_caching_enabled: ::std::option::Option<bool>,
        pub build_command: ::std::string::String,
        pub build_token_uuid: ::uuid::Uuid,
        pub deploy_command: ::std::string::String,
        pub external_script_id: ::std::string::String,
        pub path_excludes: ::std::vec::Vec<::std::string::String>,
        pub path_includes: ::std::vec::Vec<::std::string::String>,
        pub repo_connection_uuid: ::uuid::Uuid,
        pub root_directory: ::std::string::String,
        pub trigger_name: ::std::string::String,
    }

    impl BuildsCreateTriggerRequest {
        pub fn builder() -> crate::core::builder::BuildsCreateTriggerRequest {
            Default::default()
        }
    }
