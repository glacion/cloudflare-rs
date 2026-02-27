use crate::bot::types::*;

    ///`BotManagementApiResponseCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "$ref": "#/components/schemas/bot-management_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/bot-management_messages"
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        true
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementApiResponseCommon {
        pub errors: BotManagementMessages,
        pub messages: BotManagementMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl BotManagementApiResponseCommon {
        pub fn builder() -> crate::bot::builder::BotManagementApiResponseCommon {
            Default::default()
        }
    }

    ///`BotManagementApiResponseCommonFailure`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "result",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "examples": [
    ///        [
    ///          {
    ///            "code": 7003,
    ///            "message": "No route for the URI"
    ///          }
    ///        ]
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/bot-management_messages"
    ///        }
    ///      ],
    ///      "minLength": 1
    ///    },
    ///    "messages": {
    ///      "examples": [
    ///        []
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/bot-management_messages"
    ///        }
    ///      ]
    ///    },
    ///    "result": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        null
    ///      ]
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        false
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<BotManagementApiResponseCommonFailureErrorsItem>,
        pub messages: BotManagementMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl BotManagementApiResponseCommonFailure {
        pub fn builder() -> crate::bot::builder::BotManagementApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`BotManagementApiResponseCommonFailureErrorsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "documentation_url": {
    ///      "type": "string"
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    },
    ///    "source": {
    ///      "type": "object",
    ///      "properties": {
    ///        "pointer": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<BotManagementApiResponseCommonFailureErrorsItemSource>,
    }

    impl BotManagementApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::bot::builder::BotManagementApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`BotManagementApiResponseCommonFailureErrorsItemSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pointer": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for BotManagementApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl BotManagementApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::bot::builder::BotManagementApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`BotManagementApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementApiResponseSingle(pub BotManagementApiResponseCommon);

    impl ::std::ops::Deref for BotManagementApiResponseSingle {
        type Target = BotManagementApiResponseCommon;
        fn deref(&self) -> &BotManagementApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementApiResponseSingle> for BotManagementApiResponseCommon {
        fn from(value: BotManagementApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<BotManagementApiResponseCommon> for BotManagementApiResponseSingle {
        fn from(value: BotManagementApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///Automatically update to the newest bot detection models created by Cloudflare as they are released. [Learn more.](https://developers.cloudflare.com/bots/reference/machine-learning-models#model-versions-and-release-notes)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Automatically update to the newest bot detection models created by Cloudflare as they are released. [Learn more.](https://developers.cloudflare.com/bots/reference/machine-learning-models#model-versions-and-release-notes)",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementAutoUpdateModel(pub bool);

    impl ::std::ops::Deref for BotManagementAutoUpdateModel {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementAutoUpdateModel> for bool {
        fn from(value: BotManagementAutoUpdateModel) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementAutoUpdateModel {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementAutoUpdateModel {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementAutoUpdateModel {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementAutoUpdateModel {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementAutoUpdateModel {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`BotManagementBaseConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "ai_bots_protection": {
    ///      "$ref": "#/components/schemas/bot-management_ai_bots_protection"
    ///    },
    ///    "cf_robots_variant": {
    ///      "$ref": "#/components/schemas/bot-management_cf_robots_variant"
    ///    },
    ///    "crawler_protection": {
    ///      "$ref": "#/components/schemas/bot-management_crawler_protection"
    ///    },
    ///    "enable_js": {
    ///      "$ref": "#/components/schemas/bot-management_enable_js"
    ///    },
    ///    "is_robots_txt_managed": {
    ///      "$ref": "#/components/schemas/bot-management_is_robots_txt_managed"
    ///    },
    ///    "using_latest_model": {
    ///      "$ref": "#/components/schemas/bot-management_using_latest_model"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementBaseConfig {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_bots_protection: ::std::option::Option<BotManagementAiBotsProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cf_robots_variant: ::std::option::Option<BotManagementCfRobotsVariant>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub crawler_protection: ::std::option::Option<BotManagementCrawlerProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enable_js: ::std::option::Option<BotManagementEnableJs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_robots_txt_managed: ::std::option::Option<BotManagementIsRobotsTxtManaged>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub using_latest_model: ::std::option::Option<BotManagementUsingLatestModel>,
    }

    impl ::std::default::Default for BotManagementBaseConfig {
        fn default() -> Self {
            Self {
                ai_bots_protection: Default::default(),
                cf_robots_variant: Default::default(),
                crawler_protection: Default::default(),
                enable_js: Default::default(),
                is_robots_txt_managed: Default::default(),
                using_latest_model: Default::default(),
            }
        }
    }

    impl BotManagementBaseConfig {
        pub fn builder() -> crate::bot::builder::BotManagementBaseConfig {
            Default::default()
        }
    }

    ///Indicates that the bot management cookie can be placed on end user
    /// devices accessing the site. Defaults to true
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicates that the bot management cookie can be placed
    /// on end user devices accessing the site. Defaults to true",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementBmCookieEnabled(pub bool);

    impl ::std::ops::Deref for BotManagementBmCookieEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementBmCookieEnabled> for bool {
        fn from(value: BotManagementBmCookieEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementBmCookieEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementBmCookieEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementBmCookieEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementBmCookieEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementBmCookieEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`BotManagementBmSubscriptionConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "BM Enterprise Subscription",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_base_config"
    ///    },
    ///    {
    ///      "properties": {
    ///        "auto_update_model": {
    ///          "$ref": "#/components/schemas/bot-management_auto_update_model"
    ///        },
    ///        "bm_cookie_enabled": {
    ///          "$ref": "#/components/schemas/bot-management_bm_cookie_enabled"
    ///        },
    ///        "stale_zone_configuration": {
    ///          "title": "stale_zone_configuration",
    ///          "description": "A read-only field that shows which unauthorized
    /// settings are currently active on the zone. These settings typically
    /// result from upgrades or downgrades.",
    ///          "readOnly": true,
    ///          "type": "object",
    ///          "properties": {
    ///            "fight_mode": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_fight_mode_turned_on"
    ///            },
    ///            "optimize_wordpress": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_optimize_wordpress_turned_on"
    ///            },
    ///            "sbfm_definitely_automated": {
    ///              "$ref":
    /// "#/components/schemas/
    /// bot-management_sbfm_definitely_automated_turned_on"
    ///            },
    ///            "sbfm_likely_automated": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_sbfm_likely_automated_turned_on"
    ///            },
    ///            "sbfm_static_resource_protection": {
    ///              "$ref":
    /// "#/components/schemas/
    /// bot-management_sbfm_static_resource_protection_turned_on"
    ///            },
    ///            "sbfm_verified_bots": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_sbfm_verified_bots_turned_on"
    ///            }
    ///          }
    ///        },
    ///        "suppress_session_score": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_suppress_session_score"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementBmSubscriptionConfig {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_bots_protection: ::std::option::Option<BotManagementAiBotsProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub auto_update_model: ::std::option::Option<BotManagementAutoUpdateModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bm_cookie_enabled: ::std::option::Option<BotManagementBmCookieEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cf_robots_variant: ::std::option::Option<BotManagementCfRobotsVariant>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub crawler_protection: ::std::option::Option<BotManagementCrawlerProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enable_js: ::std::option::Option<BotManagementEnableJs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_robots_txt_managed: ::std::option::Option<BotManagementIsRobotsTxtManaged>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stale_zone_configuration: ::std::option::Option<StaleZoneConfiguration>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub suppress_session_score: ::std::option::Option<BotManagementSuppressSessionScore>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub using_latest_model: ::std::option::Option<BotManagementUsingLatestModel>,
    }

    impl ::std::default::Default for BotManagementBmSubscriptionConfig {
        fn default() -> Self {
            Self {
                ai_bots_protection: Default::default(),
                auto_update_model: Default::default(),
                bm_cookie_enabled: Default::default(),
                cf_robots_variant: Default::default(),
                crawler_protection: Default::default(),
                enable_js: Default::default(),
                is_robots_txt_managed: Default::default(),
                stale_zone_configuration: Default::default(),
                suppress_session_score: Default::default(),
                using_latest_model: Default::default(),
            }
        }
    }

    impl BotManagementBmSubscriptionConfig {
        pub fn builder() -> crate::bot::builder::BotManagementBmSubscriptionConfig {
            Default::default()
        }
    }

    ///`BotManagementBotFightModeConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Bot Fight Mode",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_base_config"
    ///    },
    ///    {
    ///      "properties": {
    ///        "fight_mode": {
    ///          "$ref": "#/components/schemas/bot-management_fight_mode"
    ///        },
    ///        "stale_zone_configuration": {
    ///          "title": "stale_zone_configuration",
    ///          "description": "A read-only field that shows which unauthorized
    /// settings are currently active on the zone. These settings typically
    /// result from upgrades or downgrades.",
    ///          "readOnly": true,
    ///          "type": "object",
    ///          "properties": {
    ///            "optimize_wordpress": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_optimize_wordpress_turned_on"
    ///            },
    ///            "sbfm_definitely_automated": {
    ///              "$ref":
    /// "#/components/schemas/
    /// bot-management_sbfm_definitely_automated_turned_on"
    ///            },
    ///            "sbfm_likely_automated": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_sbfm_likely_automated_turned_on"
    ///            },
    ///            "sbfm_static_resource_protection": {
    ///              "$ref":
    /// "#/components/schemas/
    /// bot-management_sbfm_static_resource_protection_turned_on"
    ///            },
    ///            "sbfm_verified_bots": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_sbfm_verified_bots_turned_on"
    ///            },
    ///            "suppress_session_score": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_suppress_session_score_turned_off"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementBotFightModeConfig {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_bots_protection: ::std::option::Option<BotManagementAiBotsProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cf_robots_variant: ::std::option::Option<BotManagementCfRobotsVariant>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub crawler_protection: ::std::option::Option<BotManagementCrawlerProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enable_js: ::std::option::Option<BotManagementEnableJs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fight_mode: ::std::option::Option<BotManagementFightMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_robots_txt_managed: ::std::option::Option<BotManagementIsRobotsTxtManaged>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stale_zone_configuration: ::std::option::Option<StaleZoneConfiguration>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub using_latest_model: ::std::option::Option<BotManagementUsingLatestModel>,
    }

    impl ::std::default::Default for BotManagementBotFightModeConfig {
        fn default() -> Self {
            Self {
                ai_bots_protection: Default::default(),
                cf_robots_variant: Default::default(),
                crawler_protection: Default::default(),
                enable_js: Default::default(),
                fight_mode: Default::default(),
                is_robots_txt_managed: Default::default(),
                stale_zone_configuration: Default::default(),
                using_latest_model: Default::default(),
            }
        }
    }

    impl BotManagementBotFightModeConfig {
        pub fn builder() -> crate::bot::builder::BotManagementBotFightModeConfig {
            Default::default()
        }
    }

    ///`BotManagementBotManagementResponseBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "oneOf": [
    ///            {
    ///              "$ref":
    /// "#/components/schemas/bot-management_bot_fight_mode_config"
    ///            },
    ///            {
    ///              "$ref":
    /// "#/components/schemas/bot-management_sbfm_definitely_config"
    ///            },
    ///            {
    ///              "$ref":
    /// "#/components/schemas/bot-management_sbfm_likely_config"
    ///            },
    ///            {
    ///              "$ref":
    /// "#/components/schemas/bot-management_bm_subscription_config"
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementBotManagementResponseBody {
        pub errors: BotManagementMessages,
        pub messages: BotManagementMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<BotManagementBotManagementResponseBodyResult>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl BotManagementBotManagementResponseBody {
        pub fn builder() -> crate::bot::builder::BotManagementBotManagementResponseBody {
            Default::default()
        }
    }

    ///`BotManagementBotManagementResponseBodyResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_bot_fight_mode_config"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/bot-management_sbfm_definitely_config"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_sbfm_likely_config"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/bot-management_bm_subscription_config"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum BotManagementBotManagementResponseBodyResult {
        BotFightModeConfig(BotManagementBotFightModeConfig),
        SbfmDefinitelyConfig(BotManagementSbfmDefinitelyConfig),
        SbfmLikelyConfig(BotManagementSbfmLikelyConfig),
        BmSubscriptionConfig(BotManagementBmSubscriptionConfig),
    }

    impl ::std::convert::From<BotManagementBotFightModeConfig>
        for BotManagementBotManagementResponseBodyResult
    {
        fn from(value: BotManagementBotFightModeConfig) -> Self {
            Self::BotFightModeConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementSbfmDefinitelyConfig>
        for BotManagementBotManagementResponseBodyResult
    {
        fn from(value: BotManagementSbfmDefinitelyConfig) -> Self {
            Self::SbfmDefinitelyConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementSbfmLikelyConfig>
        for BotManagementBotManagementResponseBodyResult
    {
        fn from(value: BotManagementSbfmLikelyConfig) -> Self {
            Self::SbfmLikelyConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementBmSubscriptionConfig>
        for BotManagementBotManagementResponseBodyResult
    {
        fn from(value: BotManagementBmSubscriptionConfig) -> Self {
            Self::BmSubscriptionConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementBotFightModeConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementBotFightModeConfig) -> Self {
            Self::BotFightModeConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementSbfmDefinitelyConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementSbfmDefinitelyConfig) -> Self {
            Self::SbfmDefinitelyConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementSbfmLikelyConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementSbfmLikelyConfig) -> Self {
            Self::SbfmLikelyConfig(value)
        }
    }

    impl ::std::convert::From<BotManagementBmSubscriptionConfig> for BotManagementConfigSingle {
        fn from(value: BotManagementBmSubscriptionConfig) -> Self {
            Self::BmSubscriptionConfig(value)
        }
    }

    ///Use lightweight, invisible JavaScript detections to improve Bot Management. [Learn more about JavaScript Detections](https://developers.cloudflare.com/bots/reference/javascript-detections/).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use lightweight, invisible JavaScript detections to improve Bot Management. [Learn more about JavaScript Detections](https://developers.cloudflare.com/bots/reference/javascript-detections/).",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementEnableJs(pub bool);

    impl ::std::ops::Deref for BotManagementEnableJs {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementEnableJs> for bool {
        fn from(value: BotManagementEnableJs) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementEnableJs {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementEnableJs {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementEnableJs {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementEnableJs {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementEnableJs {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether to enable Bot Fight Mode.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to enable Bot Fight Mode.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementFightMode(pub bool);

    impl ::std::ops::Deref for BotManagementFightMode {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementFightMode> for bool {
        fn from(value: BotManagementFightMode) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementFightMode {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementFightMode {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementFightMode {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementFightMode {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementFightMode {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Indicates that the zone's Bot Fight Mode is turned on.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "fight_mode",
    ///  "description": "Indicates that the zone's Bot Fight Mode is turned
    /// on.",
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementFightModeTurnedOn(pub bool);

    impl ::std::ops::Deref for BotManagementFightModeTurnedOn {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementFightModeTurnedOn> for bool {
        fn from(value: BotManagementFightModeTurnedOn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementFightModeTurnedOn {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementFightModeTurnedOn {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementFightModeTurnedOn {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementFightModeTurnedOn {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementFightModeTurnedOn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Enable cloudflare managed robots.txt. If an existing robots.txt is
    /// detected, then managed robots.txt will be prepended to the existing
    /// robots.txt.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Enable cloudflare managed robots.txt. If an existing
    /// robots.txt is detected, then managed robots.txt will be prepended to the
    /// existing robots.txt.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementIsRobotsTxtManaged(pub bool);

    impl ::std::ops::Deref for BotManagementIsRobotsTxtManaged {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementIsRobotsTxtManaged> for bool {
        fn from(value: BotManagementIsRobotsTxtManaged) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementIsRobotsTxtManaged {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementIsRobotsTxtManaged {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementIsRobotsTxtManaged {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementIsRobotsTxtManaged {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementIsRobotsTxtManaged {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`BotManagementMessages`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    []
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "uniqueItems": true,
    ///    "required": [
    ///      "code",
    ///      "message"
    ///    ],
    ///    "properties": {
    ///      "code": {
    ///        "type": "integer",
    ///        "minimum": 1000.0
    ///      },
    ///      "documentation_url": {
    ///        "type": "string"
    ///      },
    ///      "message": {
    ///        "type": "string"
    ///      },
    ///      "source": {
    ///        "type": "object",
    ///        "properties": {
    ///          "pointer": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementMessages(pub ::std::vec::Vec<BotManagementMessagesItem>);

    impl ::std::ops::Deref for BotManagementMessages {
        type Target = ::std::vec::Vec<BotManagementMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<BotManagementMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementMessages> for ::std::vec::Vec<BotManagementMessagesItem> {
        fn from(value: BotManagementMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<BotManagementMessagesItem>> for BotManagementMessages {
        fn from(value: ::std::vec::Vec<BotManagementMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`BotManagementMessagesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "documentation_url": {
    ///      "type": "string"
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    },
    ///    "source": {
    ///      "type": "object",
    ///      "properties": {
    ///        "pointer": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<BotManagementMessagesItemSource>,
    }

    impl BotManagementMessagesItem {
        pub fn builder() -> crate::bot::builder::BotManagementMessagesItem {
            Default::default()
        }
    }

    ///`BotManagementMessagesItemSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pointer": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for BotManagementMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl BotManagementMessagesItemSource {
        pub fn builder() -> crate::bot::builder::BotManagementMessagesItemSource {
            Default::default()
        }
    }

    ///`BotManagementMetricRequests`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "metric",
    ///    "requests"
    ///  ],
    ///  "properties": {
    ///    "metric": {
    ///      "type": "string"
    ///    },
    ///    "requests": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementMetricRequests {
        pub metric: ::std::string::String,
        pub requests: i64,
    }

    impl BotManagementMetricRequests {
        pub fn builder() -> crate::bot::builder::BotManagementMetricRequests {
            Default::default()
        }
    }

    ///Whether to optimize Super Bot Fight Mode protections for Wordpress.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to optimize Super Bot Fight Mode protections
    /// for Wordpress.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementOptimizeWordpress(pub bool);

    impl ::std::ops::Deref for BotManagementOptimizeWordpress {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementOptimizeWordpress> for bool {
        fn from(value: BotManagementOptimizeWordpress) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementOptimizeWordpress {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementOptimizeWordpress {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementOptimizeWordpress {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementOptimizeWordpress {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementOptimizeWordpress {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Indicates that the zone's wordpress optimization for SBFM is turned on.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "optimize_wordpress",
    ///  "description": "Indicates that the zone's wordpress optimization for
    /// SBFM is turned on.",
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementOptimizeWordpressTurnedOn(pub bool);

    impl ::std::ops::Deref for BotManagementOptimizeWordpressTurnedOn {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementOptimizeWordpressTurnedOn> for bool {
        fn from(value: BotManagementOptimizeWordpressTurnedOn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementOptimizeWordpressTurnedOn {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementOptimizeWordpressTurnedOn {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementOptimizeWordpressTurnedOn {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementOptimizeWordpressTurnedOn {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementOptimizeWordpressTurnedOn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Top attributes contributing to the feedback sample. Keys include
    /// topASNs, topCountries, topHosts, topIPs, topJA3Hashes, topJA4s,
    /// topPaths, topUserAgents.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Top attributes contributing to the feedback sample.
    /// Keys include topASNs, topCountries, topHosts, topIPs, topJA3Hashes,
    /// topJA4s, topPaths, topUserAgents.",
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "type": "array",
    ///    "items": {
    ///      "$ref": "#/components/schemas/bot-management_metric_requests"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementRequestsByAttribute(
        pub  ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<BotManagementMetricRequests>,
        >,
    );

    impl ::std::ops::Deref for BotManagementRequestsByAttribute {
        type Target = ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<BotManagementMetricRequests>,
        >;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<BotManagementMetricRequests>,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementRequestsByAttribute>
        for ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<BotManagementMetricRequests>,
        >
    {
        fn from(value: BotManagementRequestsByAttribute) -> Self {
            value.0
        }
    }

    ///Map of bot scores (1-99) to request counts. Sum must equal `requests`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Map of bot scores (1-99) to request counts. Sum must
    /// equal `requests`.",
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "type": "integer",
    ///    "format": "int64"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementRequestsByScore(
        pub ::std::collections::HashMap<::std::string::String, i64>,
    );

    impl ::std::ops::Deref for BotManagementRequestsByScore {
        type Target = ::std::collections::HashMap<::std::string::String, i64>;
        fn deref(&self) -> &::std::collections::HashMap<::std::string::String, i64> {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementRequestsByScore>
        for ::std::collections::HashMap<::std::string::String, i64>
    {
        fn from(value: BotManagementRequestsByScore) -> Self {
            value.0
        }
    }

    ///Map of score source to request counts. Sum must equal `requests`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Map of score source to request counts. Sum must equal
    /// `requests`.",
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "type": "integer",
    ///    "format": "int64"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementRequestsByScoreSrc(
        pub ::std::collections::HashMap<::std::string::String, i64>,
    );

    impl ::std::ops::Deref for BotManagementRequestsByScoreSrc {
        type Target = ::std::collections::HashMap<::std::string::String, i64>;
        fn deref(&self) -> &::std::collections::HashMap<::std::string::String, i64> {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementRequestsByScoreSrc>
        for ::std::collections::HashMap<::std::string::String, i64>
    {
        fn from(value: BotManagementRequestsByScoreSrc) -> Self {
            value.0
        }
    }

    ///`BotManagementSbfmDefinitelyConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "SBFM Pro Plan",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_base_config"
    ///    },
    ///    {
    ///      "properties": {
    ///        "optimize_wordpress": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_optimize_wordpress"
    ///        },
    ///        "sbfm_definitely_automated": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_sbfm_definitely_automated"
    ///        },
    ///        "sbfm_static_resource_protection": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_sbfm_static_resource_protection"
    ///        },
    ///        "sbfm_verified_bots": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_sbfm_verified_bots"
    ///        },
    ///        "stale_zone_configuration": {
    ///          "title": "stale_zone_configuration",
    ///          "description": "A read-only field that shows which unauthorized
    /// settings are currently active on the zone. These settings typically
    /// result from upgrades or downgrades.",
    ///          "readOnly": true,
    ///          "type": "object",
    ///          "properties": {
    ///            "fight_mode": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_fight_mode_turned_on"
    ///            },
    ///            "sbfm_likely_automated": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_sbfm_likely_automated_turned_on"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementSbfmDefinitelyConfig {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_bots_protection: ::std::option::Option<BotManagementAiBotsProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cf_robots_variant: ::std::option::Option<BotManagementCfRobotsVariant>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub crawler_protection: ::std::option::Option<BotManagementCrawlerProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enable_js: ::std::option::Option<BotManagementEnableJs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_robots_txt_managed: ::std::option::Option<BotManagementIsRobotsTxtManaged>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub optimize_wordpress: ::std::option::Option<BotManagementOptimizeWordpress>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sbfm_definitely_automated: ::std::option::Option<BotManagementSbfmDefinitelyAutomated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sbfm_static_resource_protection:
            ::std::option::Option<BotManagementSbfmStaticResourceProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sbfm_verified_bots: ::std::option::Option<BotManagementSbfmVerifiedBots>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stale_zone_configuration: ::std::option::Option<StaleZoneConfiguration>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub using_latest_model: ::std::option::Option<BotManagementUsingLatestModel>,
    }

    impl ::std::default::Default for BotManagementSbfmDefinitelyConfig {
        fn default() -> Self {
            Self {
                ai_bots_protection: Default::default(),
                cf_robots_variant: Default::default(),
                crawler_protection: Default::default(),
                enable_js: Default::default(),
                is_robots_txt_managed: Default::default(),
                optimize_wordpress: Default::default(),
                sbfm_definitely_automated: Default::default(),
                sbfm_static_resource_protection: Default::default(),
                sbfm_verified_bots: Default::default(),
                stale_zone_configuration: Default::default(),
                using_latest_model: Default::default(),
            }
        }
    }

    impl BotManagementSbfmDefinitelyConfig {
        pub fn builder() -> crate::bot::builder::BotManagementSbfmDefinitelyConfig {
            Default::default()
        }
    }

    ///`BotManagementSbfmLikelyConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "SBFM Biz Plan",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/bot-management_base_config"
    ///    },
    ///    {
    ///      "properties": {
    ///        "optimize_wordpress": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_optimize_wordpress"
    ///        },
    ///        "sbfm_definitely_automated": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_sbfm_definitely_automated"
    ///        },
    ///        "sbfm_likely_automated": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_sbfm_likely_automated"
    ///        },
    ///        "sbfm_static_resource_protection": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_sbfm_static_resource_protection"
    ///        },
    ///        "sbfm_verified_bots": {
    ///          "$ref":
    /// "#/components/schemas/bot-management_sbfm_verified_bots"
    ///        },
    ///        "stale_zone_configuration": {
    ///          "title": "stale_zone_configuration",
    ///          "description": "A read-only field that shows which unauthorized
    /// settings are currently active on the zone. These settings typically
    /// result from upgrades or downgrades.",
    ///          "readOnly": true,
    ///          "type": "object",
    ///          "properties": {
    ///            "fight_mode": {
    ///              "$ref":
    /// "#/components/schemas/bot-management_fight_mode_turned_on"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct BotManagementSbfmLikelyConfig {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_bots_protection: ::std::option::Option<BotManagementAiBotsProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cf_robots_variant: ::std::option::Option<BotManagementCfRobotsVariant>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub crawler_protection: ::std::option::Option<BotManagementCrawlerProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enable_js: ::std::option::Option<BotManagementEnableJs>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_robots_txt_managed: ::std::option::Option<BotManagementIsRobotsTxtManaged>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub optimize_wordpress: ::std::option::Option<BotManagementOptimizeWordpress>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sbfm_definitely_automated: ::std::option::Option<BotManagementSbfmDefinitelyAutomated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sbfm_likely_automated: ::std::option::Option<BotManagementSbfmLikelyAutomated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sbfm_static_resource_protection:
            ::std::option::Option<BotManagementSbfmStaticResourceProtection>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sbfm_verified_bots: ::std::option::Option<BotManagementSbfmVerifiedBots>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stale_zone_configuration: ::std::option::Option<StaleZoneConfiguration>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub using_latest_model: ::std::option::Option<BotManagementUsingLatestModel>,
    }

    impl ::std::default::Default for BotManagementSbfmLikelyConfig {
        fn default() -> Self {
            Self {
                ai_bots_protection: Default::default(),
                cf_robots_variant: Default::default(),
                crawler_protection: Default::default(),
                enable_js: Default::default(),
                is_robots_txt_managed: Default::default(),
                optimize_wordpress: Default::default(),
                sbfm_definitely_automated: Default::default(),
                sbfm_likely_automated: Default::default(),
                sbfm_static_resource_protection: Default::default(),
                sbfm_verified_bots: Default::default(),
                stale_zone_configuration: Default::default(),
                using_latest_model: Default::default(),
            }
        }
    }

    impl BotManagementSbfmLikelyConfig {
        pub fn builder() -> crate::bot::builder::BotManagementSbfmLikelyConfig {
            Default::default()
        }
    }

    ///Super Bot Fight Mode (SBFM) to enable static resource protection.
    ///Enable if static resources on your application need bot protection.
    ///Note: Static resource protection can also result in legitimate traffic
    /// being blocked.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Super Bot Fight Mode (SBFM) to enable static resource
    /// protection.\nEnable if static resources on your application need bot
    /// protection.\nNote: Static resource protection can also result in
    /// legitimate traffic being blocked.\n",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementSbfmStaticResourceProtection(pub bool);

    impl ::std::ops::Deref for BotManagementSbfmStaticResourceProtection {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementSbfmStaticResourceProtection> for bool {
        fn from(value: BotManagementSbfmStaticResourceProtection) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementSbfmStaticResourceProtection {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementSbfmStaticResourceProtection {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementSbfmStaticResourceProtection {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementSbfmStaticResourceProtection {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementSbfmStaticResourceProtection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether to disable tracking the highest bot score for a session in the
    /// Bot Management cookie.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to disable tracking the highest bot score for a
    /// session in the Bot Management cookie.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementSuppressSessionScore(pub bool);

    impl ::std::ops::Deref for BotManagementSuppressSessionScore {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementSuppressSessionScore> for bool {
        fn from(value: BotManagementSuppressSessionScore) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementSuppressSessionScore {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementSuppressSessionScore {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementSuppressSessionScore {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementSuppressSessionScore {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementSuppressSessionScore {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Indicates that the zone's session score tracking is disabled.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "suppress_session_score",
    ///  "description": "Indicates that the zone's session score tracking is
    /// disabled.",
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementSuppressSessionScoreTurnedOff(pub bool);

    impl ::std::ops::Deref for BotManagementSuppressSessionScoreTurnedOff {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementSuppressSessionScoreTurnedOff> for bool {
        fn from(value: BotManagementSuppressSessionScoreTurnedOff) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementSuppressSessionScoreTurnedOff {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementSuppressSessionScoreTurnedOff {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementSuppressSessionScoreTurnedOff {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementSuppressSessionScoreTurnedOff {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementSuppressSessionScoreTurnedOff {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A read-only field that indicates whether the zone currently is running
    /// the latest ML model.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A read-only field that indicates whether the zone
    /// currently is running the latest ML model.\n",
    ///  "readOnly": true,
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct BotManagementUsingLatestModel(pub bool);

    impl ::std::ops::Deref for BotManagementUsingLatestModel {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<BotManagementUsingLatestModel> for bool {
        fn from(value: BotManagementUsingLatestModel) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for BotManagementUsingLatestModel {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for BotManagementUsingLatestModel {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for BotManagementUsingLatestModel {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for BotManagementUsingLatestModel {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for BotManagementUsingLatestModel {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
