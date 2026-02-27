use crate::accounts::types::*;

    ///`AccountsTurnstileWidgetCreateBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "domains",
    ///    "mode",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "bot_fight_mode": {
    ///      "$ref": "#/components/schemas/turnstile_bot_fight_mode"
    ///    },
    ///    "clearance_level": {
    ///      "$ref": "#/components/schemas/turnstile_clearance_level"
    ///    },
    ///    "domains": {
    ///      "$ref": "#/components/schemas/turnstile_domains"
    ///    },
    ///    "ephemeral_id": {
    ///      "$ref": "#/components/schemas/turnstile_ephemeral_id"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/turnstile_widget_mode"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/turnstile_name"
    ///    },
    ///    "offlabel": {
    ///      "$ref": "#/components/schemas/turnstile_offlabel"
    ///    },
    ///    "region": {
    ///      "$ref": "#/components/schemas/turnstile_region"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AccountsTurnstileWidgetCreateBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bot_fight_mode: ::std::option::Option<TurnstileBotFightMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub clearance_level: ::std::option::Option<TurnstileClearanceLevel>,
        pub domains: TurnstileDomains,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ephemeral_id: ::std::option::Option<TurnstileEphemeralId>,
        pub mode: TurnstileWidgetMode,
        pub name: TurnstileName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub offlabel: ::std::option::Option<TurnstileOfflabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub region: ::std::option::Option<TurnstileRegion>,
    }

    impl AccountsTurnstileWidgetCreateBody {
        pub fn builder() -> crate::accounts::builder::AccountsTurnstileWidgetCreateBody {
            Default::default()
        }
    }

    ///`AccountsTurnstileWidgetRotateSecretBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "invalidate_immediately": {
    ///      "$ref": "#/components/schemas/turnstile_invalidate_immediately"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AccountsTurnstileWidgetRotateSecretBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invalidate_immediately: ::std::option::Option<TurnstileInvalidateImmediately>,
    }

    impl ::std::default::Default for AccountsTurnstileWidgetRotateSecretBody {
        fn default() -> Self {
            Self {
                invalidate_immediately: Default::default(),
            }
        }
    }

    impl AccountsTurnstileWidgetRotateSecretBody {
        pub fn builder() -> crate::accounts::builder::AccountsTurnstileWidgetRotateSecretBody {
            Default::default()
        }
    }

    ///`AccountsTurnstileWidgetUpdateBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "domains",
    ///    "mode",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "bot_fight_mode": {
    ///      "$ref": "#/components/schemas/turnstile_bot_fight_mode"
    ///    },
    ///    "clearance_level": {
    ///      "$ref": "#/components/schemas/turnstile_clearance_level"
    ///    },
    ///    "domains": {
    ///      "$ref": "#/components/schemas/turnstile_domains"
    ///    },
    ///    "ephemeral_id": {
    ///      "$ref": "#/components/schemas/turnstile_ephemeral_id"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/turnstile_widget_mode"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/turnstile_name"
    ///    },
    ///    "offlabel": {
    ///      "$ref": "#/components/schemas/turnstile_offlabel"
    ///    },
    ///    "region": {
    ///      "$ref": "#/components/schemas/turnstile_region"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AccountsTurnstileWidgetUpdateBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bot_fight_mode: ::std::option::Option<TurnstileBotFightMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub clearance_level: ::std::option::Option<TurnstileClearanceLevel>,
        pub domains: TurnstileDomains,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ephemeral_id: ::std::option::Option<TurnstileEphemeralId>,
        pub mode: TurnstileWidgetMode,
        pub name: TurnstileName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub offlabel: ::std::option::Option<TurnstileOfflabel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub region: ::std::option::Option<TurnstileRegion>,
    }

    impl AccountsTurnstileWidgetUpdateBody {
        pub fn builder() -> crate::accounts::builder::AccountsTurnstileWidgetUpdateBody {
            Default::default()
        }
    }
