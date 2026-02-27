use crate::autorag::types::*;

    ///`AutoragConfigAiSearchBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "query"
    ///  ],
    ///  "properties": {
    ///    "filters": {
    ///      "anyOf": [
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "key",
    ///            "type",
    ///            "value"
    ///          ],
    ///          "properties": {
    ///            "key": {
    ///              "type": "string"
    ///            },
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "eq",
    ///                "ne",
    ///                "gt",
    ///                "gte",
    ///                "lt",
    ///                "lte"
    ///              ]
    ///            },
    ///            "value": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string"
    ///                },
    ///                {
    ///                  "type": "number"
    ///                },
    ///                {
    ///                  "type": "boolean"
    ///                }
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "filters",
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "filters": {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object",
    ///                "required": [
    ///                  "key",
    ///                  "type",
    ///                  "value"
    ///                ],
    ///                "properties": {
    ///                  "key": {
    ///                    "type": "string"
    ///                  },
    ///                  "type": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "eq",
    ///                      "ne",
    ///                      "gt",
    ///                      "gte",
    ///                      "lt",
    ///                      "lte"
    ///                    ]
    ///                  },
    ///                  "value": {
    ///                    "anyOf": [
    ///                      {
    ///                        "type": "string"
    ///                      },
    ///                      {
    ///                        "type": "number"
    ///                      },
    ///                      {
    ///                        "type": "boolean"
    ///                      }
    ///                    ]
    ///                  }
    ///                }
    ///              }
    ///            },
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "and",
    ///                "or"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    "max_num_results": {
    ///      "type": "integer",
    ///      "maximum": 50.0,
    ///      "minimum": 1.0
    ///    },
    ///    "model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "anthropic/claude-3-7-sonnet",
    ///            "anthropic/claude-sonnet-4",
    ///            "anthropic/claude-opus-4",
    ///            "anthropic/claude-3-5-haiku",
    ///            "cerebras/qwen-3-235b-a22b-instruct",
    ///            "cerebras/qwen-3-235b-a22b-thinking",
    ///            "cerebras/llama-3.3-70b",
    ///            "cerebras/llama-4-maverick-17b-128e-instruct",
    ///            "cerebras/llama-4-scout-17b-16e-instruct",
    ///            "cerebras/gpt-oss-120b",
    ///            "google-ai-studio/gemini-2.5-flash",
    ///            "google-ai-studio/gemini-2.5-pro",
    ///            "grok/grok-4",
    ///            "groq/llama-3.3-70b-versatile",
    ///            "groq/llama-3.1-8b-instant",
    ///            "openai/gpt-5",
    ///            "openai/gpt-5-mini",
    ///            "openai/gpt-5-nano"
    ///          ]
    ///        },
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            ""
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    "query": {
    ///      "type": "string"
    ///    },
    ///    "ranking_options": {
    ///      "type": "object",
    ///      "properties": {
    ///        "ranker": {
    ///          "type": "string"
    ///        },
    ///        "score_threshold": {
    ///          "type": "number",
    ///          "maximum": 1.0,
    ///          "minimum": 0.0
    ///        }
    ///      }
    ///    },
    ///    "reranking": {
    ///      "type": "object",
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "model": {
    ///          "anyOf": [
    ///            {
    ///              "type": "string",
    ///              "enum": [
    ///                "@cf/baai/bge-reranker-base"
    ///              ]
    ///            },
    ///            {
    ///              "type": "string",
    ///              "enum": [
    ///                ""
    ///              ]
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    "rewrite_query": {
    ///      "type": "boolean"
    ///    },
    ///    "stream": {
    ///      "type": "boolean"
    ///    },
    ///    "system_prompt": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigAiSearchBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filters: ::std::option::Option<AutoragConfigAiSearchBodyFilters>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub max_num_results: ::std::option::Option<::std::num::NonZeroU64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<AutoragConfigAiSearchBodyModel>,
        pub query: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ranking_options: ::std::option::Option<AutoragConfigAiSearchBodyRankingOptions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking: ::std::option::Option<AutoragConfigAiSearchBodyReranking>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_query: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stream: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub system_prompt: ::std::option::Option<::std::string::String>,
    }

    impl AutoragConfigAiSearchBody {
        pub fn builder() -> crate::autorag::builder::AutoragConfigAiSearchBody {
            Default::default()
        }
    }

    ///`AutoragConfigAiSearchBodyFilters`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "key",
    ///        "type",
    ///        "value"
    ///      ],
    ///      "properties": {
    ///        "key": {
    ///          "type": "string"
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "eq",
    ///            "ne",
    ///            "gt",
    ///            "gte",
    ///            "lt",
    ///            "lte"
    ///          ]
    ///        },
    ///        "value": {
    ///          "anyOf": [
    ///            {
    ///              "type": "string"
    ///            },
    ///            {
    ///              "type": "number"
    ///            },
    ///            {
    ///              "type": "boolean"
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "filters",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "filters": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "key",
    ///              "type",
    ///              "value"
    ///            ],
    ///            "properties": {
    ///              "key": {
    ///                "type": "string"
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "eq",
    ///                  "ne",
    ///                  "gt",
    ///                  "gte",
    ///                  "lt",
    ///                  "lte"
    ///                ]
    ///              },
    ///              "value": {
    ///                "anyOf": [
    ///                  {
    ///                    "type": "string"
    ///                  },
    ///                  {
    ///                    "type": "number"
    ///                  },
    ///                  {
    ///                    "type": "boolean"
    ///                  }
    ///                ]
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "and",
    ///            "or"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AutoragConfigAiSearchBodyFilters {
        Variant0 {
            key: ::std::string::String,
            #[serde(rename = "type")]
            type_: AutoragConfigAiSearchBodyFiltersVariant0Type,
            value: AutoragConfigAiSearchBodyFiltersVariant0Value,
        },
        Variant1 {
            filters: ::std::vec::Vec<AutoragConfigAiSearchBodyFiltersVariant1FiltersItem>,
            #[serde(rename = "type")]
            type_: AutoragConfigAiSearchBodyFiltersVariant1Type,
        },
    }

    ///`AutoragConfigAiSearchBodyFiltersVariant0Value`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AutoragConfigAiSearchBodyFiltersVariant0Value {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AutoragConfigAiSearchBodyFiltersVariant0Value {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AutoragConfigAiSearchBodyFiltersVariant0Value {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AutoragConfigAiSearchBodyFiltersVariant0Value {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///`AutoragConfigAiSearchBodyFiltersVariant1FiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "type",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "ne",
    ///        "gt",
    ///        "gte",
    ///        "lt",
    ///        "lte"
    ///      ]
    ///    },
    ///    "value": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string"
    ///        },
    ///        {
    ///          "type": "number"
    ///        },
    ///        {
    ///          "type": "boolean"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigAiSearchBodyFiltersVariant1FiltersItem {
        pub key: ::std::string::String,
        #[serde(rename = "type")]
        pub type_: AutoragConfigAiSearchBodyFiltersVariant1FiltersItemType,
        pub value: AutoragConfigAiSearchBodyFiltersVariant1FiltersItemValue,
    }

    impl AutoragConfigAiSearchBodyFiltersVariant1FiltersItem {
        pub fn builder() -> crate::autorag::builder::AutoragConfigAiSearchBodyFiltersVariant1FiltersItem {
            Default::default()
        }
    }

    ///`AutoragConfigAiSearchBodyFiltersVariant1FiltersItemValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AutoragConfigAiSearchBodyFiltersVariant1FiltersItemValue {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AutoragConfigAiSearchBodyFiltersVariant1FiltersItemValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AutoragConfigAiSearchBodyFiltersVariant1FiltersItemValue {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AutoragConfigAiSearchBodyFiltersVariant1FiltersItemValue {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///`AutoragConfigAiSearchBodyModel`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "anthropic/claude-3-7-sonnet",
    ///        "anthropic/claude-sonnet-4",
    ///        "anthropic/claude-opus-4",
    ///        "anthropic/claude-3-5-haiku",
    ///        "cerebras/qwen-3-235b-a22b-instruct",
    ///        "cerebras/qwen-3-235b-a22b-thinking",
    ///        "cerebras/llama-3.3-70b",
    ///        "cerebras/llama-4-maverick-17b-128e-instruct",
    ///        "cerebras/llama-4-scout-17b-16e-instruct",
    ///        "cerebras/gpt-oss-120b",
    ///        "google-ai-studio/gemini-2.5-flash",
    ///        "google-ai-studio/gemini-2.5-pro",
    ///        "grok/grok-4",
    ///        "groq/llama-3.3-70b-versatile",
    ///        "groq/llama-3.1-8b-instant",
    ///        "openai/gpt-5",
    ///        "openai/gpt-5-mini",
    ///        "openai/gpt-5-nano"
    ///      ]
    ///    },
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        ""
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigAiSearchBodyModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AutoragConfigAiSearchBodyModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AutoragConfigAiSearchBodyModelSubtype1>,
    }

    impl ::std::default::Default for AutoragConfigAiSearchBodyModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AutoragConfigAiSearchBodyModel {
        pub fn builder() -> crate::autorag::builder::AutoragConfigAiSearchBodyModel {
            Default::default()
        }
    }

    ///`AutoragConfigAiSearchBodyRankingOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "ranker": {
    ///      "type": "string"
    ///    },
    ///    "score_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigAiSearchBodyRankingOptions {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ranker: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub score_threshold: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for AutoragConfigAiSearchBodyRankingOptions {
        fn default() -> Self {
            Self {
                ranker: Default::default(),
                score_threshold: Default::default(),
            }
        }
    }

    impl AutoragConfigAiSearchBodyRankingOptions {
        pub fn builder() -> crate::autorag::builder::AutoragConfigAiSearchBodyRankingOptions {
            Default::default()
        }
    }

    ///`AutoragConfigAiSearchBodyReranking`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/baai/bge-reranker-base"
    ///          ]
    ///        },
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            ""
    ///          ]
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigAiSearchBodyReranking {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<AutoragConfigAiSearchBodyRerankingModel>,
    }

    impl ::std::default::Default for AutoragConfigAiSearchBodyReranking {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                model: Default::default(),
            }
        }
    }

    impl AutoragConfigAiSearchBodyReranking {
        pub fn builder() -> crate::autorag::builder::AutoragConfigAiSearchBodyReranking {
            Default::default()
        }
    }

    ///`AutoragConfigAiSearchBodyRerankingModel`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        "@cf/baai/bge-reranker-base"
    ///      ]
    ///    },
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        ""
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigAiSearchBodyRerankingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AutoragConfigAiSearchBodyRerankingModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AutoragConfigAiSearchBodyRerankingModelSubtype1>,
    }

    impl ::std::default::Default for AutoragConfigAiSearchBodyRerankingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AutoragConfigAiSearchBodyRerankingModel {
        pub fn builder() -> crate::autorag::builder::AutoragConfigAiSearchBodyRerankingModel {
            Default::default()
        }
    }

    ///rag id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "rag id",
    ///  "examples": [
    ///    "my-rag"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AutoragConfigAiSearchId(::std::string::String);

    impl ::std::ops::Deref for AutoragConfigAiSearchId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AutoragConfigAiSearchId> for ::std::string::String {
        fn from(value: AutoragConfigAiSearchId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AutoragConfigAiSearchId {
        type Err = crate::autorag::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AutoragConfigAiSearchId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AutoragConfigAiSearchId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AutoragConfigAiSearchId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AutoragConfigAiSearchId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::autorag::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///rag id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "rag id",
    ///  "examples": [
    ///    "my-rag"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AutoragConfigFilesId(::std::string::String);

    impl ::std::ops::Deref for AutoragConfigFilesId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AutoragConfigFilesId> for ::std::string::String {
        fn from(value: AutoragConfigFilesId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AutoragConfigFilesId {
        type Err = crate::autorag::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AutoragConfigFilesId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AutoragConfigFilesId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AutoragConfigFilesId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AutoragConfigFilesId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::autorag::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///rag id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "rag id",
    ///  "examples": [
    ///    "my-rag"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AutoragConfigGetJobId(::std::string::String);

    impl ::std::ops::Deref for AutoragConfigGetJobId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AutoragConfigGetJobId> for ::std::string::String {
        fn from(value: AutoragConfigGetJobId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AutoragConfigGetJobId {
        type Err = crate::autorag::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AutoragConfigGetJobId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AutoragConfigGetJobId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AutoragConfigGetJobId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AutoragConfigGetJobId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::autorag::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///rag id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "rag id",
    ///  "examples": [
    ///    "my-rag"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AutoragConfigListJobLogsId(::std::string::String);

    impl ::std::ops::Deref for AutoragConfigListJobLogsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AutoragConfigListJobLogsId> for ::std::string::String {
        fn from(value: AutoragConfigListJobLogsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AutoragConfigListJobLogsId {
        type Err = crate::autorag::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AutoragConfigListJobLogsId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AutoragConfigListJobLogsId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AutoragConfigListJobLogsId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AutoragConfigListJobLogsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::autorag::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///rag id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "rag id",
    ///  "examples": [
    ///    "my-rag"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AutoragConfigListJobsId(::std::string::String);

    impl ::std::ops::Deref for AutoragConfigListJobsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AutoragConfigListJobsId> for ::std::string::String {
        fn from(value: AutoragConfigListJobsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AutoragConfigListJobsId {
        type Err = crate::autorag::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AutoragConfigListJobsId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AutoragConfigListJobsId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AutoragConfigListJobsId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AutoragConfigListJobsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::autorag::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AutoragConfigSearchBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "query"
    ///  ],
    ///  "properties": {
    ///    "filters": {
    ///      "anyOf": [
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "key",
    ///            "type",
    ///            "value"
    ///          ],
    ///          "properties": {
    ///            "key": {
    ///              "type": "string"
    ///            },
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "eq",
    ///                "ne",
    ///                "gt",
    ///                "gte",
    ///                "lt",
    ///                "lte"
    ///              ]
    ///            },
    ///            "value": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string"
    ///                },
    ///                {
    ///                  "type": "number"
    ///                },
    ///                {
    ///                  "type": "boolean"
    ///                }
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "filters",
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "filters": {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object",
    ///                "required": [
    ///                  "key",
    ///                  "type",
    ///                  "value"
    ///                ],
    ///                "properties": {
    ///                  "key": {
    ///                    "type": "string"
    ///                  },
    ///                  "type": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "eq",
    ///                      "ne",
    ///                      "gt",
    ///                      "gte",
    ///                      "lt",
    ///                      "lte"
    ///                    ]
    ///                  },
    ///                  "value": {
    ///                    "anyOf": [
    ///                      {
    ///                        "type": "string"
    ///                      },
    ///                      {
    ///                        "type": "number"
    ///                      },
    ///                      {
    ///                        "type": "boolean"
    ///                      }
    ///                    ]
    ///                  }
    ///                }
    ///              }
    ///            },
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "and",
    ///                "or"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    "max_num_results": {
    ///      "type": "integer",
    ///      "maximum": 50.0,
    ///      "minimum": 1.0
    ///    },
    ///    "query": {
    ///      "type": "string"
    ///    },
    ///    "ranking_options": {
    ///      "type": "object",
    ///      "properties": {
    ///        "ranker": {
    ///          "type": "string"
    ///        },
    ///        "score_threshold": {
    ///          "type": "number",
    ///          "maximum": 1.0,
    ///          "minimum": 0.0
    ///        }
    ///      }
    ///    },
    ///    "reranking": {
    ///      "type": "object",
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "model": {
    ///          "anyOf": [
    ///            {
    ///              "type": "string",
    ///              "enum": [
    ///                "@cf/baai/bge-reranker-base"
    ///              ]
    ///            },
    ///            {
    ///              "type": "string",
    ///              "enum": [
    ///                ""
    ///              ]
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    "rewrite_query": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigSearchBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filters: ::std::option::Option<AutoragConfigSearchBodyFilters>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub max_num_results: ::std::option::Option<::std::num::NonZeroU64>,
        pub query: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ranking_options: ::std::option::Option<AutoragConfigSearchBodyRankingOptions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking: ::std::option::Option<AutoragConfigSearchBodyReranking>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_query: ::std::option::Option<bool>,
    }

    impl AutoragConfigSearchBody {
        pub fn builder() -> crate::autorag::builder::AutoragConfigSearchBody {
            Default::default()
        }
    }

    ///`AutoragConfigSearchBodyFilters`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "key",
    ///        "type",
    ///        "value"
    ///      ],
    ///      "properties": {
    ///        "key": {
    ///          "type": "string"
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "eq",
    ///            "ne",
    ///            "gt",
    ///            "gte",
    ///            "lt",
    ///            "lte"
    ///          ]
    ///        },
    ///        "value": {
    ///          "anyOf": [
    ///            {
    ///              "type": "string"
    ///            },
    ///            {
    ///              "type": "number"
    ///            },
    ///            {
    ///              "type": "boolean"
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "filters",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "filters": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "key",
    ///              "type",
    ///              "value"
    ///            ],
    ///            "properties": {
    ///              "key": {
    ///                "type": "string"
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "eq",
    ///                  "ne",
    ///                  "gt",
    ///                  "gte",
    ///                  "lt",
    ///                  "lte"
    ///                ]
    ///              },
    ///              "value": {
    ///                "anyOf": [
    ///                  {
    ///                    "type": "string"
    ///                  },
    ///                  {
    ///                    "type": "number"
    ///                  },
    ///                  {
    ///                    "type": "boolean"
    ///                  }
    ///                ]
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "and",
    ///            "or"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AutoragConfigSearchBodyFilters {
        Variant0 {
            key: ::std::string::String,
            #[serde(rename = "type")]
            type_: AutoragConfigSearchBodyFiltersVariant0Type,
            value: AutoragConfigSearchBodyFiltersVariant0Value,
        },
        Variant1 {
            filters: ::std::vec::Vec<AutoragConfigSearchBodyFiltersVariant1FiltersItem>,
            #[serde(rename = "type")]
            type_: AutoragConfigSearchBodyFiltersVariant1Type,
        },
    }

    ///`AutoragConfigSearchBodyFiltersVariant0Value`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AutoragConfigSearchBodyFiltersVariant0Value {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AutoragConfigSearchBodyFiltersVariant0Value {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AutoragConfigSearchBodyFiltersVariant0Value {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AutoragConfigSearchBodyFiltersVariant0Value {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///`AutoragConfigSearchBodyFiltersVariant1FiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "type",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "ne",
    ///        "gt",
    ///        "gte",
    ///        "lt",
    ///        "lte"
    ///      ]
    ///    },
    ///    "value": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string"
    ///        },
    ///        {
    ///          "type": "number"
    ///        },
    ///        {
    ///          "type": "boolean"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigSearchBodyFiltersVariant1FiltersItem {
        pub key: ::std::string::String,
        #[serde(rename = "type")]
        pub type_: AutoragConfigSearchBodyFiltersVariant1FiltersItemType,
        pub value: AutoragConfigSearchBodyFiltersVariant1FiltersItemValue,
    }

    impl AutoragConfigSearchBodyFiltersVariant1FiltersItem {
        pub fn builder() -> crate::autorag::builder::AutoragConfigSearchBodyFiltersVariant1FiltersItem {
            Default::default()
        }
    }

    ///`AutoragConfigSearchBodyFiltersVariant1FiltersItemValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AutoragConfigSearchBodyFiltersVariant1FiltersItemValue {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AutoragConfigSearchBodyFiltersVariant1FiltersItemValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AutoragConfigSearchBodyFiltersVariant1FiltersItemValue {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AutoragConfigSearchBodyFiltersVariant1FiltersItemValue {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///`AutoragConfigSearchBodyRankingOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "ranker": {
    ///      "type": "string"
    ///    },
    ///    "score_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigSearchBodyRankingOptions {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ranker: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub score_threshold: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for AutoragConfigSearchBodyRankingOptions {
        fn default() -> Self {
            Self {
                ranker: Default::default(),
                score_threshold: Default::default(),
            }
        }
    }

    impl AutoragConfigSearchBodyRankingOptions {
        pub fn builder() -> crate::autorag::builder::AutoragConfigSearchBodyRankingOptions {
            Default::default()
        }
    }

    ///`AutoragConfigSearchBodyReranking`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/baai/bge-reranker-base"
    ///          ]
    ///        },
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            ""
    ///          ]
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigSearchBodyReranking {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<AutoragConfigSearchBodyRerankingModel>,
    }

    impl ::std::default::Default for AutoragConfigSearchBodyReranking {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                model: Default::default(),
            }
        }
    }

    impl AutoragConfigSearchBodyReranking {
        pub fn builder() -> crate::autorag::builder::AutoragConfigSearchBodyReranking {
            Default::default()
        }
    }

    ///`AutoragConfigSearchBodyRerankingModel`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        "@cf/baai/bge-reranker-base"
    ///      ]
    ///    },
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        ""
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AutoragConfigSearchBodyRerankingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AutoragConfigSearchBodyRerankingModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AutoragConfigSearchBodyRerankingModelSubtype1>,
    }

    impl ::std::default::Default for AutoragConfigSearchBodyRerankingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AutoragConfigSearchBodyRerankingModel {
        pub fn builder() -> crate::autorag::builder::AutoragConfigSearchBodyRerankingModel {
            Default::default()
        }
    }

    ///rag id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "rag id",
    ///  "examples": [
    ///    "my-rag"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AutoragConfigSearchId(::std::string::String);

    impl ::std::ops::Deref for AutoragConfigSearchId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AutoragConfigSearchId> for ::std::string::String {
        fn from(value: AutoragConfigSearchId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AutoragConfigSearchId {
        type Err = crate::autorag::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AutoragConfigSearchId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AutoragConfigSearchId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AutoragConfigSearchId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AutoragConfigSearchId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::autorag::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///rag id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "rag id",
    ///  "examples": [
    ///    "my-rag"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AutoragConfigSyncId(::std::string::String);

    impl ::std::ops::Deref for AutoragConfigSyncId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AutoragConfigSyncId> for ::std::string::String {
        fn from(value: AutoragConfigSyncId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AutoragConfigSyncId {
        type Err = crate::autorag::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AutoragConfigSyncId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AutoragConfigSyncId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AutoragConfigSyncId {
        type Error = crate::autorag::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::autorag::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AutoragConfigSyncId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::autorag::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
