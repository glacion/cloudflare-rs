use crate::core::types::*;

    ///`CreateZoneRulesetBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/rulesets_Ruleset"
    ///    },
    ///    {
    ///      "required": [
    ///        "kind",
    ///        "name",
    ///        "phase"
    ///      ],
    ///      "properties": {
    ///        "kind": {
    ///          "$ref": "#/components/schemas/rulesets_RulesetKind"
    ///        },
    ///        "phase": {
    ///          "$ref": "#/components/schemas/rulesets_RulesetPhase"
    ///        },
    ///        "rules": {
    ///          "$ref": "#/components/schemas/rulesets_RequestRules"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateZoneRulesetBody {
        ///An informative description of the ruleset.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub id: RulesetsRulesetId,
        pub kind: RulesetsRulesetKind,
        ///The timestamp of when the ruleset was last modified.
        pub last_updated: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The human-readable name of the ruleset.
        pub name: Name,
        pub phase: RulesetsRulesetPhase,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rules: ::std::option::Option<RulesetsRequestRules>,
        pub version: RulesetsRulesetVersion,
    }

    impl CreateZoneRulesetBody {
        pub fn builder() -> crate::core::builder::CreateZoneRulesetBody {
            Default::default()
        }
    }

mod by;

pub use by::*;
