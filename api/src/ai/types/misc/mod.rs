use crate::ai::types::*;

    ///`AiSearchCreateInstancesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "source",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "ai_gateway_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "ai_search_model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "chunk": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "chunk_overlap": {
    ///      "type": "integer",
    ///      "maximum": 30.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "chunk_size": {
    ///      "type": "integer",
    ///      "minimum": 64.0,
    ///      "x-auditable": true
    ///    },
    ///    "custom_metadata": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "data_type",
    ///          "field_name"
    ///        ],
    ///        "properties": {
    ///          "data_type": {
    ///            "type": "string",
    ///            "enum": [
    ///              "text",
    ///              "number",
    ///              "boolean"
    ///            ]
    ///          },
    ///          "field_name": {
    ///            "type": "string",
    ///            "maxLength": 64,
    ///            "minLength": 1
    ///          }
    ///        }
    ///      },
    ///      "maxItems": 5,
    ///      "x-auditable": true
    ///    },
    ///    "embedding_model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/qwen/qwen3-embedding-0.6b",
    ///            "@cf/baai/bge-m3",
    ///            "@cf/baai/bge-large-en-v1.5",
    ///            "@cf/google/embeddinggemma-300m",
    ///            "google-ai-studio/gemini-embedding-001",
    ///            "openai/text-embedding-3-small",
    ///            "openai/text-embedding-3-large"
    ///          ]
    ///        },
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            ""
    ///          ]
    ///        }
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "fusion_method": {
    ///      "type": "string",
    ///      "enum": [
    ///        "max",
    ///        "rrf"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "hybrid_search_enabled": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "id": {
    ///      "description": "Use your AI Search ID.",
    ///      "examples": [
    ///        "my-ai-search"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 32,
    ///      "minLength": 1,
    ///      "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///      "x-auditable": true
    ///    },
    ///    "max_num_results": {
    ///      "type": "integer",
    ///      "maximum": 50.0,
    ///      "minimum": 1.0,
    ///      "x-auditable": true
    ///    },
    ///    "metadata": {
    ///      "type": "object",
    ///      "properties": {
    ///        "created_from_aisearch_wizard": {
    ///          "type": "boolean"
    ///        },
    ///        "worker_domain": {
    ///          "type": "string"
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "public_endpoint_params": {
    ///      "type": "object",
    ///      "properties": {
    ///        "authorized_hosts": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "chat_completions_endpoint": {
    ///          "type": "object",
    ///          "properties": {
    ///            "disabled": {
    ///              "description": "Disable chat completions endpoint for this
    /// public endpoint",
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        },
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "mcp": {
    ///          "type": "object",
    ///          "properties": {
    ///            "description": {
    ///              "type": "string"
    ///            },
    ///            "disabled": {
    ///              "description": "Disable MCP endpoint for this public
    /// endpoint",
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        },
    ///        "rate_limit": {
    ///          "type": "object",
    ///          "properties": {
    ///            "period_ms": {
    ///              "type": "integer",
    ///              "maximum": 3600000.0,
    ///              "minimum": 60000.0
    ///            },
    ///            "requests": {
    ///              "type": "integer",
    ///              "minimum": 1.0
    ///            },
    ///            "technique": {
    ///              "type": "string",
    ///              "enum": [
    ///                "fixed",
    ///                "sliding"
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        "search_endpoint": {
    ///          "type": "object",
    ///          "properties": {
    ///            "disabled": {
    ///              "description": "Disable search endpoint for this public
    /// endpoint",
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "reranking": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "reranking_model": {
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
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "retrieval_options": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "properties": {
    ///        "keyword_match_mode": {
    ///          "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///          "type": "string",
    ///          "enum": [
    ///            "exact_match",
    ///            "fuzzy_match"
    ///          ]
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "rewrite_model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "rewrite_query": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "score_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "source": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "source_params": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "properties": {
    ///        "exclude_items": {
    ///          "description": "List of path patterns to exclude. Uses
    /// micromatch glob syntax: * matches within a path segment, ** matches
    /// across path segments (e.g., /admin/** matches /admin/users and
    /// /admin/settings/advanced)",
    ///          "examples": [
    ///            [
    ///              "/admin/**",
    ///              "/private/**",
    ///              "**\\temp\\**"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string",
    ///            "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///          },
    ///          "maxItems": 10
    ///        },
    ///        "include_items": {
    ///          "description": "List of path patterns to include. Uses
    /// micromatch glob syntax: * matches within a path segment, ** matches
    /// across path segments (e.g., /blog/** matches /blog/post and
    /// /blog/2024/post)",
    ///          "examples": [
    ///            [
    ///              "/blog/**",
    ///              "/docs/**/*.html",
    ///              "**\\blog\\**.html"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string",
    ///            "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///          },
    ///          "maxItems": 10
    ///        },
    ///        "prefix": {
    ///          "type": "string"
    ///        },
    ///        "r2_jurisdiction": {
    ///          "type": "string"
    ///        },
    ///        "web_crawler": {
    ///          "type": "object",
    ///          "properties": {
    ///            "parse_options": {
    ///              "type": "object",
    ///              "properties": {
    ///                "include_headers": {
    ///                  "type": "object",
    ///                  "additionalProperties": {
    ///                    "type": "string",
    ///                    "maxLength": 8192
    ///                  }
    ///                },
    ///                "include_images": {
    ///                  "type": "boolean"
    ///                },
    ///                "specific_sitemaps": {
    ///                  "description": "List of specific sitemap URLs to use
    /// for crawling. Only valid when parse_type is 'sitemap'.",
    ///                  "examples": [
    ///                    [
    ///                      "https://example.com/sitemap.xml",
    ///                      "https://example.com/blog-sitemap.xml"
    ///                    ]
    ///                  ],
    ///                  "type": "array",
    ///                  "items": {
    ///                    "type": "string",
    ///                    "format": "uri"
    ///                  },
    ///                  "maxItems": 10
    ///                },
    ///                "use_browser_rendering": {
    ///                  "type": "boolean"
    ///                }
    ///              }
    ///            },
    ///            "parse_type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "sitemap",
    ///                "feed-rss"
    ///              ]
    ///            },
    ///            "store_options": {
    ///              "type": "object",
    ///              "required": [
    ///                "storage_id"
    ///              ],
    ///              "properties": {
    ///                "r2_jurisdiction": {
    ///                  "type": "string"
    ///                },
    ///                "storage_id": {
    ///                  "type": "string"
    ///                },
    ///                "storage_type": {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "r2"
    ///                  ]
    ///                }
    ///              }
    ///            }
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "token_id": {
    ///      "type": "string",
    ///      "format": "uuid",
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "r2",
    ///        "web-crawler"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_gateway_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_search_model: ::std::option::Option<AiSearchCreateInstancesBodyAiSearchModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chunk: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chunk_overlap: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chunk_size: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub custom_metadata: ::std::vec::Vec<AiSearchCreateInstancesBodyCustomMetadataItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub embedding_model: ::std::option::Option<AiSearchCreateInstancesBodyEmbeddingModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fusion_method: ::std::option::Option<AiSearchCreateInstancesBodyFusionMethod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub hybrid_search_enabled: ::std::option::Option<bool>,
        ///Use your AI Search ID.
        pub id: AiSearchCreateInstancesBodyId,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub max_num_results: ::std::option::Option<::std::num::NonZeroU64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub metadata: ::std::option::Option<AiSearchCreateInstancesBodyMetadata>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_endpoint_params:
            ::std::option::Option<AiSearchCreateInstancesBodyPublicEndpointParams>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking_model: ::std::option::Option<AiSearchCreateInstancesBodyRerankingModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retrieval_options: ::std::option::Option<AiSearchCreateInstancesBodyRetrievalOptions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_model: ::std::option::Option<AiSearchCreateInstancesBodyRewriteModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_query: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub score_threshold: ::std::option::Option<f64>,
        pub source: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source_params: ::std::option::Option<AiSearchCreateInstancesBodySourceParams>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub token_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(rename = "type")]
        pub type_: AiSearchCreateInstancesBodyType,
    }

    impl AiSearchCreateInstancesBody {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBody {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyAiSearchModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyAiSearchModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchCreateInstancesBodyAiSearchModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchCreateInstancesBodyAiSearchModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyAiSearchModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyAiSearchModel {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyAiSearchModel {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyCustomMetadataItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "data_type",
    ///    "field_name"
    ///  ],
    ///  "properties": {
    ///    "data_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "text",
    ///        "number",
    ///        "boolean"
    ///      ]
    ///    },
    ///    "field_name": {
    ///      "type": "string",
    ///      "maxLength": 64,
    ///      "minLength": 1
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyCustomMetadataItem {
        pub data_type: AiSearchCreateInstancesBodyCustomMetadataItemDataType,
        pub field_name: AiSearchCreateInstancesBodyCustomMetadataItemFieldName,
    }

    impl AiSearchCreateInstancesBodyCustomMetadataItem {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyCustomMetadataItem {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyCustomMetadataItemFieldName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchCreateInstancesBodyCustomMetadataItemFieldName(::std::string::String);

    impl ::std::ops::Deref for AiSearchCreateInstancesBodyCustomMetadataItemFieldName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchCreateInstancesBodyCustomMetadataItemFieldName>
        for ::std::string::String
    {
        fn from(value: AiSearchCreateInstancesBodyCustomMetadataItemFieldName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchCreateInstancesBodyCustomMetadataItemFieldName {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AiSearchCreateInstancesBodyCustomMetadataItemFieldName {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchCreateInstancesBodyCustomMetadataItemFieldName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchCreateInstancesBodyEmbeddingModel`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        "@cf/qwen/qwen3-embedding-0.6b",
    ///        "@cf/baai/bge-m3",
    ///        "@cf/baai/bge-large-en-v1.5",
    ///        "@cf/google/embeddinggemma-300m",
    ///        "google-ai-studio/gemini-embedding-001",
    ///        "openai/text-embedding-3-small",
    ///        "openai/text-embedding-3-large"
    ///      ]
    ///    },
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        ""
    ///      ]
    ///    }
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyEmbeddingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchCreateInstancesBodyEmbeddingModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchCreateInstancesBodyEmbeddingModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyEmbeddingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyEmbeddingModel {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyEmbeddingModel {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchCreateInstancesBodyId(::std::string::String);

    impl ::std::ops::Deref for AiSearchCreateInstancesBodyId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchCreateInstancesBodyId> for ::std::string::String {
        fn from(value: AiSearchCreateInstancesBodyId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchCreateInstancesBodyId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchCreateInstancesBodyId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchCreateInstancesBodyId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchCreateInstancesBodyId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchCreateInstancesBodyId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchCreateInstancesBodyMetadata`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created_from_aisearch_wizard": {
    ///      "type": "boolean"
    ///    },
    ///    "worker_domain": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyMetadata {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_from_aisearch_wizard: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub worker_domain: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyMetadata {
        fn default() -> Self {
            Self {
                created_from_aisearch_wizard: Default::default(),
                worker_domain: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyMetadata {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyMetadata {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyPublicEndpointParams`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "authorized_hosts": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "chat_completions_endpoint": {
    ///      "type": "object",
    ///      "properties": {
    ///        "disabled": {
    ///          "description": "Disable chat completions endpoint for this
    /// public endpoint",
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "mcp": {
    ///      "type": "object",
    ///      "properties": {
    ///        "description": {
    ///          "type": "string"
    ///        },
    ///        "disabled": {
    ///          "description": "Disable MCP endpoint for this public endpoint",
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    },
    ///    "rate_limit": {
    ///      "type": "object",
    ///      "properties": {
    ///        "period_ms": {
    ///          "type": "integer",
    ///          "maximum": 3600000.0,
    ///          "minimum": 60000.0
    ///        },
    ///        "requests": {
    ///          "type": "integer",
    ///          "minimum": 1.0
    ///        },
    ///        "technique": {
    ///          "type": "string",
    ///          "enum": [
    ///            "fixed",
    ///            "sliding"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    "search_endpoint": {
    ///      "type": "object",
    ///      "properties": {
    ///        "disabled": {
    ///          "description": "Disable search endpoint for this public
    /// endpoint",
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyPublicEndpointParams {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub authorized_hosts: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chat_completions_endpoint: ::std::option::Option<
            AiSearchCreateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mcp: ::std::option::Option<AiSearchCreateInstancesBodyPublicEndpointParamsMcp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rate_limit:
            ::std::option::Option<AiSearchCreateInstancesBodyPublicEndpointParamsRateLimit>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub search_endpoint:
            ::std::option::Option<AiSearchCreateInstancesBodyPublicEndpointParamsSearchEndpoint>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyPublicEndpointParams {
        fn default() -> Self {
            Self {
                authorized_hosts: Default::default(),
                chat_completions_endpoint: Default::default(),
                enabled: Default::default(),
                mcp: Default::default(),
                rate_limit: Default::default(),
                search_endpoint: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyPublicEndpointParams {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyPublicEndpointParams {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "disabled": {
    ///      "description": "Disable chat completions endpoint for this public
    /// endpoint",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint {
        ///Disable chat completions endpoint for this public endpoint
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<bool>,
    }

    impl AiSearchCreateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint {
        pub fn builder(
        ) -> crate::ai::builder::AiSearchCreateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint
        {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyPublicEndpointParamsMcp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "disabled": {
    ///      "description": "Disable MCP endpoint for this public endpoint",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyPublicEndpointParamsMcp {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Disable MCP endpoint for this public endpoint
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyPublicEndpointParamsMcp {
        fn default() -> Self {
            Self {
                description: Default::default(),
                disabled: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyPublicEndpointParamsMcp {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyPublicEndpointParamsMcp {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyPublicEndpointParamsRateLimit`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "period_ms": {
    ///      "type": "integer",
    ///      "maximum": 3600000.0,
    ///      "minimum": 60000.0
    ///    },
    ///    "requests": {
    ///      "type": "integer",
    ///      "minimum": 1.0
    ///    },
    ///    "technique": {
    ///      "type": "string",
    ///      "enum": [
    ///        "fixed",
    ///        "sliding"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyPublicEndpointParamsRateLimit {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub period_ms: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub requests: ::std::option::Option<::std::num::NonZeroU64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technique: ::std::option::Option<
            AiSearchCreateInstancesBodyPublicEndpointParamsRateLimitTechnique,
        >,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyPublicEndpointParamsRateLimit {
        fn default() -> Self {
            Self {
                period_ms: Default::default(),
                requests: Default::default(),
                technique: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyPublicEndpointParamsRateLimit {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyPublicEndpointParamsRateLimit {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyPublicEndpointParamsSearchEndpoint`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "disabled": {
    ///      "description": "Disable search endpoint for this public endpoint",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyPublicEndpointParamsSearchEndpoint {
        ///Disable search endpoint for this public endpoint
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyPublicEndpointParamsSearchEndpoint {
        fn default() -> Self {
            Self {
                disabled: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyPublicEndpointParamsSearchEndpoint {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyPublicEndpointParamsSearchEndpoint {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyRerankingModel`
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
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyRerankingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchCreateInstancesBodyRerankingModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchCreateInstancesBodyRerankingModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyRerankingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyRerankingModel {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyRerankingModel {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyRetrievalOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "keyword_match_mode": {
    ///      "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///      "type": "string",
    ///      "enum": [
    ///        "exact_match",
    ///        "fuzzy_match"
    ///      ]
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyRetrievalOptions {
        ///Controls how keyword search terms are matched. exact_match requires
        /// all terms to appear (AND); fuzzy_match returns results containing
        /// any term (OR). Defaults to exact_match.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub keyword_match_mode:
            ::std::option::Option<AiSearchCreateInstancesBodyRetrievalOptionsKeywordMatchMode>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyRetrievalOptions {
        fn default() -> Self {
            Self {
                keyword_match_mode: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyRetrievalOptions {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyRetrievalOptions {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodyRewriteModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodyRewriteModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchCreateInstancesBodyRewriteModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchCreateInstancesBodyRewriteModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodyRewriteModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodyRewriteModel {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodyRewriteModel {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodySourceParams`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "exclude_items": {
    ///      "description": "List of path patterns to exclude. Uses micromatch
    /// glob syntax: * matches within a path segment, ** matches across path
    /// segments (e.g., /admin/** matches /admin/users and
    /// /admin/settings/advanced)",
    ///      "examples": [
    ///        [
    ///          "/admin/**",
    ///          "/private/**",
    ///          "**\\temp\\**"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///      },
    ///      "maxItems": 10
    ///    },
    ///    "include_items": {
    ///      "description": "List of path patterns to include. Uses micromatch
    /// glob syntax: * matches within a path segment, ** matches across path
    /// segments (e.g., /blog/** matches /blog/post and /blog/2024/post)",
    ///      "examples": [
    ///        [
    ///          "/blog/**",
    ///          "/docs/**/*.html",
    ///          "**\\blog\\**.html"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///      },
    ///      "maxItems": 10
    ///    },
    ///    "prefix": {
    ///      "type": "string"
    ///    },
    ///    "r2_jurisdiction": {
    ///      "type": "string"
    ///    },
    ///    "web_crawler": {
    ///      "type": "object",
    ///      "properties": {
    ///        "parse_options": {
    ///          "type": "object",
    ///          "properties": {
    ///            "include_headers": {
    ///              "type": "object",
    ///              "additionalProperties": {
    ///                "type": "string",
    ///                "maxLength": 8192
    ///              }
    ///            },
    ///            "include_images": {
    ///              "type": "boolean"
    ///            },
    ///            "specific_sitemaps": {
    ///              "description": "List of specific sitemap URLs to use for
    /// crawling. Only valid when parse_type is 'sitemap'.",
    ///              "examples": [
    ///                [
    ///                  "https://example.com/sitemap.xml",
    ///                  "https://example.com/blog-sitemap.xml"
    ///                ]
    ///              ],
    ///              "type": "array",
    ///              "items": {
    ///                "type": "string",
    ///                "format": "uri"
    ///              },
    ///              "maxItems": 10
    ///            },
    ///            "use_browser_rendering": {
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        },
    ///        "parse_type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "sitemap",
    ///            "feed-rss"
    ///          ]
    ///        },
    ///        "store_options": {
    ///          "type": "object",
    ///          "required": [
    ///            "storage_id"
    ///          ],
    ///          "properties": {
    ///            "r2_jurisdiction": {
    ///              "type": "string"
    ///            },
    ///            "storage_id": {
    ///              "type": "string"
    ///            },
    ///            "storage_type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "r2"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodySourceParams {
        ///List of path patterns to exclude. Uses micromatch glob syntax: *
        /// matches within a path segment, ** matches across path segments
        /// (e.g., /admin/** matches /admin/users and /admin/settings/advanced)
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub exclude_items: ::std::vec::Vec<AiSearchCreateInstancesBodySourceParamsExcludeItemsItem>,
        ///List of path patterns to include. Uses micromatch glob syntax: *
        /// matches within a path segment, ** matches across path segments
        /// (e.g., /blog/** matches /blog/post and /blog/2024/post)
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub include_items: ::std::vec::Vec<AiSearchCreateInstancesBodySourceParamsIncludeItemsItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub prefix: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub r2_jurisdiction: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub web_crawler: ::std::option::Option<AiSearchCreateInstancesBodySourceParamsWebCrawler>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodySourceParams {
        fn default() -> Self {
            Self {
                exclude_items: Default::default(),
                include_items: Default::default(),
                prefix: Default::default(),
                r2_jurisdiction: Default::default(),
                web_crawler: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodySourceParams {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodySourceParams {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodySourceParamsExcludeItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchCreateInstancesBodySourceParamsExcludeItemsItem(::std::string::String);

    impl ::std::ops::Deref for AiSearchCreateInstancesBodySourceParamsExcludeItemsItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchCreateInstancesBodySourceParamsExcludeItemsItem>
        for ::std::string::String
    {
        fn from(value: AiSearchCreateInstancesBodySourceParamsExcludeItemsItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchCreateInstancesBodySourceParamsExcludeItemsItem {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AiSearchCreateInstancesBodySourceParamsExcludeItemsItem {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchCreateInstancesBodySourceParamsExcludeItemsItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchCreateInstancesBodySourceParamsIncludeItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchCreateInstancesBodySourceParamsIncludeItemsItem(::std::string::String);

    impl ::std::ops::Deref for AiSearchCreateInstancesBodySourceParamsIncludeItemsItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchCreateInstancesBodySourceParamsIncludeItemsItem>
        for ::std::string::String
    {
        fn from(value: AiSearchCreateInstancesBodySourceParamsIncludeItemsItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchCreateInstancesBodySourceParamsIncludeItemsItem {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AiSearchCreateInstancesBodySourceParamsIncludeItemsItem {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchCreateInstancesBodySourceParamsIncludeItemsItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchCreateInstancesBodySourceParamsWebCrawler`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "parse_options": {
    ///      "type": "object",
    ///      "properties": {
    ///        "include_headers": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "string",
    ///            "maxLength": 8192
    ///          }
    ///        },
    ///        "include_images": {
    ///          "type": "boolean"
    ///        },
    ///        "specific_sitemaps": {
    ///          "description": "List of specific sitemap URLs to use for
    /// crawling. Only valid when parse_type is 'sitemap'.",
    ///          "examples": [
    ///            [
    ///              "https://example.com/sitemap.xml",
    ///              "https://example.com/blog-sitemap.xml"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string",
    ///            "format": "uri"
    ///          },
    ///          "maxItems": 10
    ///        },
    ///        "use_browser_rendering": {
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    },
    ///    "parse_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "sitemap",
    ///        "feed-rss"
    ///      ]
    ///    },
    ///    "store_options": {
    ///      "type": "object",
    ///      "required": [
    ///        "storage_id"
    ///      ],
    ///      "properties": {
    ///        "r2_jurisdiction": {
    ///          "type": "string"
    ///        },
    ///        "storage_id": {
    ///          "type": "string"
    ///        },
    ///        "storage_type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "r2"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodySourceParamsWebCrawler {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub parse_options:
            ::std::option::Option<AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub parse_type:
            ::std::option::Option<AiSearchCreateInstancesBodySourceParamsWebCrawlerParseType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub store_options:
            ::std::option::Option<AiSearchCreateInstancesBodySourceParamsWebCrawlerStoreOptions>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodySourceParamsWebCrawler {
        fn default() -> Self {
            Self {
                parse_options: Default::default(),
                parse_type: Default::default(),
                store_options: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodySourceParamsWebCrawler {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodySourceParamsWebCrawler {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "include_headers": {
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "type": "string",
    ///        "maxLength": 8192
    ///      }
    ///    },
    ///    "include_images": {
    ///      "type": "boolean"
    ///    },
    ///    "specific_sitemaps": {
    ///      "description": "List of specific sitemap URLs to use for crawling.
    /// Only valid when parse_type is 'sitemap'.",
    ///      "examples": [
    ///        [
    ///          "https://example.com/sitemap.xml",
    ///          "https://example.com/blog-sitemap.xml"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uri"
    ///      },
    ///      "maxItems": 10
    ///    },
    ///    "use_browser_rendering": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptions {
        #[serde(
            default,
            skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
        )]
        pub include_headers: ::std::collections::HashMap<
            ::std::string::String,
            AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptionsIncludeHeadersValue,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub include_images: ::std::option::Option<bool>,
        ///List of specific sitemap URLs to use for crawling. Only valid when
        /// parse_type is 'sitemap'.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub specific_sitemaps: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub use_browser_rendering: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptions {
        fn default() -> Self {
            Self {
                include_headers: Default::default(),
                include_images: Default::default(),
                specific_sitemaps: Default::default(),
                use_browser_rendering: Default::default(),
            }
        }
    }

    impl AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptions {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptions {
            Default::default()
        }
    }

    ///`AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptionsIncludeHeadersValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 8192
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchCreateInstancesBodySourceParamsWebCrawlerParseOptionsIncludeHeadersValue(
        ::std::string::String,
    );

    ///`AiSearchCreateInstancesBodySourceParamsWebCrawlerStoreOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "storage_id"
    ///  ],
    ///  "properties": {
    ///    "r2_jurisdiction": {
    ///      "type": "string"
    ///    },
    ///    "storage_id": {
    ///      "type": "string"
    ///    },
    ///    "storage_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "r2"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchCreateInstancesBodySourceParamsWebCrawlerStoreOptions {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub r2_jurisdiction: ::std::option::Option<::std::string::String>,
        pub storage_id: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub storage_type: ::std::option::Option<
            AiSearchCreateInstancesBodySourceParamsWebCrawlerStoreOptionsStorageType,
        >,
    }

    impl AiSearchCreateInstancesBodySourceParamsWebCrawlerStoreOptions {
        pub fn builder() -> crate::ai::builder::AiSearchCreateInstancesBodySourceParamsWebCrawlerStoreOptions {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchDeleteInstancesId(::std::string::String);

    impl ::std::ops::Deref for AiSearchDeleteInstancesId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchDeleteInstancesId> for ::std::string::String {
        fn from(value: AiSearchDeleteInstancesId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchDeleteInstancesId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchDeleteInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchDeleteInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchDeleteInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchDeleteInstancesId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchFetchInstancesId(::std::string::String);

    impl ::std::ops::Deref for AiSearchFetchInstancesId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchFetchInstancesId> for ::std::string::String {
        fn from(value: AiSearchFetchInstancesId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchFetchInstancesId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchFetchInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchFetchInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchFetchInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchFetchInstancesId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchInstanceChangeJobStatusBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "type": "string",
    ///      "enum": [
    ///        "cancel"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceChangeJobStatusBody {
        pub action: AiSearchInstanceChangeJobStatusBodyAction,
    }

    impl AiSearchInstanceChangeJobStatusBody {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChangeJobStatusBody {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceChangeJobStatusId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceChangeJobStatusId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceChangeJobStatusId> for ::std::string::String {
        fn from(value: AiSearchInstanceChangeJobStatusId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceChangeJobStatusId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceChangeJobStatusId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceChangeJobStatusId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceChangeJobStatusId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceChangeJobStatusId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchInstanceChatCompletionBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "messages"
    ///  ],
    ///  "properties": {
    ///    "ai_search_options": {
    ///      "type": "object",
    ///      "properties": {
    ///        "query_rewrite": {
    ///          "type": "object",
    ///          "properties": {
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "model": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///                    "@cf/zai-org/glm-4.7-flash",
    ///                    "@cf/meta/llama-3.1-8b-instruct-fast",
    ///                    "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///                    "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///                    "@cf/qwen/qwen3-30b-a3b-fp8",
    ///                    "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///                    "@cf/moonshotai/kimi-k2-instruct",
    ///                    "@cf/google/gemma-3-12b-it",
    ///                    "anthropic/claude-3-7-sonnet",
    ///                    "anthropic/claude-sonnet-4",
    ///                    "anthropic/claude-opus-4",
    ///                    "anthropic/claude-3-5-haiku",
    ///                    "cerebras/qwen-3-235b-a22b-instruct",
    ///                    "cerebras/qwen-3-235b-a22b-thinking",
    ///                    "cerebras/llama-3.3-70b",
    ///                    "cerebras/llama-4-maverick-17b-128e-instruct",
    ///                    "cerebras/llama-4-scout-17b-16e-instruct",
    ///                    "cerebras/gpt-oss-120b",
    ///                    "google-ai-studio/gemini-2.5-flash",
    ///                    "google-ai-studio/gemini-2.5-pro",
    ///                    "grok/grok-4",
    ///                    "groq/llama-3.3-70b-versatile",
    ///                    "groq/llama-3.1-8b-instant",
    ///                    "openai/gpt-5",
    ///                    "openai/gpt-5-mini",
    ///                    "openai/gpt-5-nano"
    ///                  ]
    ///                },
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    ""
    ///                  ]
    ///                }
    ///              ]
    ///            },
    ///            "rewrite_prompt": {
    ///              "type": "string"
    ///            }
    ///          }
    ///        },
    ///        "reranking": {
    ///          "type": "object",
    ///          "properties": {
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "match_threshold": {
    ///              "type": "number",
    ///              "maximum": 1.0,
    ///              "minimum": 0.0
    ///            },
    ///            "model": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "@cf/baai/bge-reranker-base"
    ///                  ]
    ///                },
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    ""
    ///                  ]
    ///                }
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        "retrieval": {
    ///          "type": "object",
    ///          "properties": {
    ///            "context_expansion": {
    ///              "type": "integer",
    ///              "maximum": 3.0,
    ///              "minimum": 0.0
    ///            },
    ///            "filters": {
    ///              "type": "object",
    ///              "additionalProperties": true
    ///            },
    ///            "fusion_method": {
    ///              "type": "string",
    ///              "enum": [
    ///                "max",
    ///                "rrf"
    ///              ]
    ///            },
    ///            "keyword_match_mode": {
    ///              "description": "Controls how keyword search terms are
    /// matched. exact_match requires all terms to appear (AND); fuzzy_match
    /// returns results containing any term (OR). Defaults to exact_match.",
    ///              "type": "string",
    ///              "enum": [
    ///                "exact_match",
    ///                "fuzzy_match"
    ///              ]
    ///            },
    ///            "match_threshold": {
    ///              "type": "number",
    ///              "maximum": 1.0,
    ///              "minimum": 0.0
    ///            },
    ///            "max_num_results": {
    ///              "type": "integer",
    ///              "maximum": 50.0,
    ///              "minimum": 1.0
    ///            },
    ///            "retrieval_type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "vector",
    ///                "keyword",
    ///                "hybrid"
    ///              ]
    ///            },
    ///            "return_on_failure": {
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "messages": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "content",
    ///          "role"
    ///        ],
    ///        "properties": {
    ///          "content": {},
    ///          "role": {
    ///            "type": "string",
    ///            "enum": [
    ///              "system",
    ///              "developer",
    ///              "user",
    ///              "assistant",
    ///              "tool"
    ///            ]
    ///          }
    ///        },
    ///        "additionalProperties": true
    ///      },
    ///      "minItems": 1
    ///    },
    ///    "model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///    "stream": {
    ///      "type": "boolean"
    ///    }
    ///  },
    ///  "additionalProperties": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceChatCompletionBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_search_options:
            ::std::option::Option<AiSearchInstanceChatCompletionBodyAiSearchOptions>,
        pub messages: ::std::vec::Vec<AiSearchInstanceChatCompletionBodyMessagesItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<AiSearchInstanceChatCompletionBodyModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stream: ::std::option::Option<bool>,
    }

    impl AiSearchInstanceChatCompletionBody {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBody {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyAiSearchOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "query_rewrite": {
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
    ///                "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///                "@cf/zai-org/glm-4.7-flash",
    ///                "@cf/meta/llama-3.1-8b-instruct-fast",
    ///                "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///                "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///                "@cf/qwen/qwen3-30b-a3b-fp8",
    ///                "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///                "@cf/moonshotai/kimi-k2-instruct",
    ///                "@cf/google/gemma-3-12b-it",
    ///                "anthropic/claude-3-7-sonnet",
    ///                "anthropic/claude-sonnet-4",
    ///                "anthropic/claude-opus-4",
    ///                "anthropic/claude-3-5-haiku",
    ///                "cerebras/qwen-3-235b-a22b-instruct",
    ///                "cerebras/qwen-3-235b-a22b-thinking",
    ///                "cerebras/llama-3.3-70b",
    ///                "cerebras/llama-4-maverick-17b-128e-instruct",
    ///                "cerebras/llama-4-scout-17b-16e-instruct",
    ///                "cerebras/gpt-oss-120b",
    ///                "google-ai-studio/gemini-2.5-flash",
    ///                "google-ai-studio/gemini-2.5-pro",
    ///                "grok/grok-4",
    ///                "groq/llama-3.3-70b-versatile",
    ///                "groq/llama-3.1-8b-instant",
    ///                "openai/gpt-5",
    ///                "openai/gpt-5-mini",
    ///                "openai/gpt-5-nano"
    ///              ]
    ///            },
    ///            {
    ///              "type": "string",
    ///              "enum": [
    ///                ""
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "rewrite_prompt": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    },
    ///    "reranking": {
    ///      "type": "object",
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "match_threshold": {
    ///          "type": "number",
    ///          "maximum": 1.0,
    ///          "minimum": 0.0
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
    ///    "retrieval": {
    ///      "type": "object",
    ///      "properties": {
    ///        "context_expansion": {
    ///          "type": "integer",
    ///          "maximum": 3.0,
    ///          "minimum": 0.0
    ///        },
    ///        "filters": {
    ///          "type": "object",
    ///          "additionalProperties": true
    ///        },
    ///        "fusion_method": {
    ///          "type": "string",
    ///          "enum": [
    ///            "max",
    ///            "rrf"
    ///          ]
    ///        },
    ///        "keyword_match_mode": {
    ///          "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///          "type": "string",
    ///          "enum": [
    ///            "exact_match",
    ///            "fuzzy_match"
    ///          ]
    ///        },
    ///        "match_threshold": {
    ///          "type": "number",
    ///          "maximum": 1.0,
    ///          "minimum": 0.0
    ///        },
    ///        "max_num_results": {
    ///          "type": "integer",
    ///          "maximum": 50.0,
    ///          "minimum": 1.0
    ///        },
    ///        "retrieval_type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "vector",
    ///            "keyword",
    ///            "hybrid"
    ///          ]
    ///        },
    ///        "return_on_failure": {
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceChatCompletionBodyAiSearchOptions {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub query_rewrite:
            ::std::option::Option<AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewrite>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking:
            ::std::option::Option<AiSearchInstanceChatCompletionBodyAiSearchOptionsReranking>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retrieval:
            ::std::option::Option<AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrieval>,
    }

    impl ::std::default::Default for AiSearchInstanceChatCompletionBodyAiSearchOptions {
        fn default() -> Self {
            Self {
                query_rewrite: Default::default(),
                reranking: Default::default(),
                retrieval: Default::default(),
            }
        }
    }

    impl AiSearchInstanceChatCompletionBodyAiSearchOptions {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBodyAiSearchOptions {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewrite`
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
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///    "rewrite_prompt": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewrite {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewriteModel,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_prompt: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewrite {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                model: Default::default(),
                rewrite_prompt: Default::default(),
            }
        }
    }

    impl AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewrite {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewrite {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewriteModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    pub struct AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewriteModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewriteModelSubtype0,
        >,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewriteModelSubtype1,
        >,
    }

    impl AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewriteModel {
        pub fn builder(
        ) -> crate::ai::builder::AiSearchInstanceChatCompletionBodyAiSearchOptionsQueryRewriteModel {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyAiSearchOptionsReranking`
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
    ///    "match_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0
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
    pub struct AiSearchInstanceChatCompletionBodyAiSearchOptionsReranking {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub match_threshold: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model:
            ::std::option::Option<AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModel>,
    }

    impl ::std::default::Default for AiSearchInstanceChatCompletionBodyAiSearchOptionsReranking {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                match_threshold: Default::default(),
                model: Default::default(),
            }
        }
    }

    impl AiSearchInstanceChatCompletionBodyAiSearchOptionsReranking {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBodyAiSearchOptionsReranking {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModel`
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
    pub struct AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModelSubtype0,
        >,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModelSubtype1,
        >,
    }

    impl ::std::default::Default for AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModel {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBodyAiSearchOptionsRerankingModel
        {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrieval`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "context_expansion": {
    ///      "type": "integer",
    ///      "maximum": 3.0,
    ///      "minimum": 0.0
    ///    },
    ///    "filters": {
    ///      "type": "object",
    ///      "additionalProperties": true
    ///    },
    ///    "fusion_method": {
    ///      "type": "string",
    ///      "enum": [
    ///        "max",
    ///        "rrf"
    ///      ]
    ///    },
    ///    "keyword_match_mode": {
    ///      "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///      "type": "string",
    ///      "enum": [
    ///        "exact_match",
    ///        "fuzzy_match"
    ///      ]
    ///    },
    ///    "match_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0
    ///    },
    ///    "max_num_results": {
    ///      "type": "integer",
    ///      "maximum": 50.0,
    ///      "minimum": 1.0
    ///    },
    ///    "retrieval_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "vector",
    ///        "keyword",
    ///        "hybrid"
    ///      ]
    ///    },
    ///    "return_on_failure": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrieval {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_expansion: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub filters: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fusion_method: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrievalFusionMethod,
        >,
        ///Controls how keyword search terms are matched. exact_match requires
        /// all terms to appear (AND); fuzzy_match returns results containing
        /// any term (OR). Defaults to exact_match.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub keyword_match_mode: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrievalKeywordMatchMode,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub match_threshold: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub max_num_results: ::std::option::Option<::std::num::NonZeroU64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retrieval_type: ::std::option::Option<
            AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrievalRetrievalType,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub return_on_failure: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrieval {
        fn default() -> Self {
            Self {
                context_expansion: Default::default(),
                filters: Default::default(),
                fusion_method: Default::default(),
                keyword_match_mode: Default::default(),
                match_threshold: Default::default(),
                max_num_results: Default::default(),
                retrieval_type: Default::default(),
                return_on_failure: Default::default(),
            }
        }
    }

    impl AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrieval {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBodyAiSearchOptionsRetrieval {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyMessagesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "content",
    ///    "role"
    ///  ],
    ///  "properties": {
    ///    "content": {},
    ///    "role": {
    ///      "type": "string",
    ///      "enum": [
    ///        "system",
    ///        "developer",
    ///        "user",
    ///        "assistant",
    ///        "tool"
    ///      ]
    ///    }
    ///  },
    ///  "additionalProperties": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceChatCompletionBodyMessagesItem {
        pub content: ::serde_json::Value,
        pub role: AiSearchInstanceChatCompletionBodyMessagesItemRole,
    }

    impl AiSearchInstanceChatCompletionBodyMessagesItem {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBodyMessagesItem {
            Default::default()
        }
    }

    ///`AiSearchInstanceChatCompletionBodyModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    pub struct AiSearchInstanceChatCompletionBodyModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchInstanceChatCompletionBodyModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchInstanceChatCompletionBodyModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchInstanceChatCompletionBodyModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchInstanceChatCompletionBodyModel {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceChatCompletionBodyModel {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceChatCompletionId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceChatCompletionId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceChatCompletionId> for ::std::string::String {
        fn from(value: AiSearchInstanceChatCompletionId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceChatCompletionId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceChatCompletionId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceChatCompletionId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceChatCompletionId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceChatCompletionId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceCreateJobId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceCreateJobId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceCreateJobId> for ::std::string::String {
        fn from(value: AiSearchInstanceCreateJobId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceCreateJobId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceCreateJobId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceCreateJobId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceCreateJobId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceCreateJobId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchInstanceCreateOrUpdateItemBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "next_action"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "next_action": {
    ///      "type": "string",
    ///      "enum": [
    ///        "INDEX"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceCreateOrUpdateItemBody {
        pub key: ::std::string::String,
        pub next_action: AiSearchInstanceCreateOrUpdateItemBodyNextAction,
    }

    impl AiSearchInstanceCreateOrUpdateItemBody {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceCreateOrUpdateItemBody {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceCreateOrUpdateItemId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceCreateOrUpdateItemId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceCreateOrUpdateItemId> for ::std::string::String {
        fn from(value: AiSearchInstanceCreateOrUpdateItemId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceCreateOrUpdateItemId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceCreateOrUpdateItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceCreateOrUpdateItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceCreateOrUpdateItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceCreateOrUpdateItemId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceGetItemId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceGetItemId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceGetItemId> for ::std::string::String {
        fn from(value: AiSearchInstanceGetItemId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceGetItemId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceGetItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceGetItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceGetItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceGetItemId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceGetJobId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceGetJobId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceGetJobId> for ::std::string::String {
        fn from(value: AiSearchInstanceGetJobId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceGetJobId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceGetJobId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceGetJobId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceGetJobId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceGetJobId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceListItemsId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceListItemsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceListItemsId> for ::std::string::String {
        fn from(value: AiSearchInstanceListItemsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceListItemsId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceListItemsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceListItemsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceListItemsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceListItemsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceListJobLogsId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceListJobLogsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceListJobLogsId> for ::std::string::String {
        fn from(value: AiSearchInstanceListJobLogsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceListJobLogsId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceListJobLogsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceListJobLogsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceListJobLogsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceListJobLogsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceListJobsId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceListJobsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceListJobsId> for ::std::string::String {
        fn from(value: AiSearchInstanceListJobsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceListJobsId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceListJobsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceListJobsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceListJobsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceListJobsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchInstanceSearchBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "messages"
    ///  ],
    ///  "properties": {
    ///    "ai_search_options": {
    ///      "type": "object",
    ///      "properties": {
    ///        "query_rewrite": {
    ///          "type": "object",
    ///          "properties": {
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "model": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///                    "@cf/zai-org/glm-4.7-flash",
    ///                    "@cf/meta/llama-3.1-8b-instruct-fast",
    ///                    "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///                    "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///                    "@cf/qwen/qwen3-30b-a3b-fp8",
    ///                    "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///                    "@cf/moonshotai/kimi-k2-instruct",
    ///                    "@cf/google/gemma-3-12b-it",
    ///                    "anthropic/claude-3-7-sonnet",
    ///                    "anthropic/claude-sonnet-4",
    ///                    "anthropic/claude-opus-4",
    ///                    "anthropic/claude-3-5-haiku",
    ///                    "cerebras/qwen-3-235b-a22b-instruct",
    ///                    "cerebras/qwen-3-235b-a22b-thinking",
    ///                    "cerebras/llama-3.3-70b",
    ///                    "cerebras/llama-4-maverick-17b-128e-instruct",
    ///                    "cerebras/llama-4-scout-17b-16e-instruct",
    ///                    "cerebras/gpt-oss-120b",
    ///                    "google-ai-studio/gemini-2.5-flash",
    ///                    "google-ai-studio/gemini-2.5-pro",
    ///                    "grok/grok-4",
    ///                    "groq/llama-3.3-70b-versatile",
    ///                    "groq/llama-3.1-8b-instant",
    ///                    "openai/gpt-5",
    ///                    "openai/gpt-5-mini",
    ///                    "openai/gpt-5-nano"
    ///                  ]
    ///                },
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    ""
    ///                  ]
    ///                }
    ///              ]
    ///            },
    ///            "rewrite_prompt": {
    ///              "type": "string"
    ///            }
    ///          }
    ///        },
    ///        "reranking": {
    ///          "type": "object",
    ///          "properties": {
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "match_threshold": {
    ///              "type": "number",
    ///              "maximum": 1.0,
    ///              "minimum": 0.0
    ///            },
    ///            "model": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "@cf/baai/bge-reranker-base"
    ///                  ]
    ///                },
    ///                {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    ""
    ///                  ]
    ///                }
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        "retrieval": {
    ///          "type": "object",
    ///          "properties": {
    ///            "context_expansion": {
    ///              "type": "integer",
    ///              "maximum": 3.0,
    ///              "minimum": 0.0
    ///            },
    ///            "filters": {
    ///              "type": "object",
    ///              "additionalProperties": true
    ///            },
    ///            "fusion_method": {
    ///              "type": "string",
    ///              "enum": [
    ///                "max",
    ///                "rrf"
    ///              ]
    ///            },
    ///            "keyword_match_mode": {
    ///              "description": "Controls how keyword search terms are
    /// matched. exact_match requires all terms to appear (AND); fuzzy_match
    /// returns results containing any term (OR). Defaults to exact_match.",
    ///              "type": "string",
    ///              "enum": [
    ///                "exact_match",
    ///                "fuzzy_match"
    ///              ]
    ///            },
    ///            "match_threshold": {
    ///              "type": "number",
    ///              "maximum": 1.0,
    ///              "minimum": 0.0
    ///            },
    ///            "max_num_results": {
    ///              "type": "integer",
    ///              "maximum": 50.0,
    ///              "minimum": 1.0
    ///            },
    ///            "retrieval_type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "vector",
    ///                "keyword",
    ///                "hybrid"
    ///              ]
    ///            },
    ///            "return_on_failure": {
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "messages": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "content",
    ///          "role"
    ///        ],
    ///        "properties": {
    ///          "content": {},
    ///          "role": {
    ///            "type": "string",
    ///            "enum": [
    ///              "system",
    ///              "developer",
    ///              "user",
    ///              "assistant",
    ///              "tool"
    ///            ]
    ///          }
    ///        },
    ///        "additionalProperties": true
    ///      },
    ///      "minItems": 1
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceSearchBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_search_options: ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptions>,
        pub messages: ::std::vec::Vec<AiSearchInstanceSearchBodyMessagesItem>,
    }

    impl AiSearchInstanceSearchBody {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBody {
            Default::default()
        }
    }

    ///`AiSearchInstanceSearchBodyAiSearchOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "query_rewrite": {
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
    ///                "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///                "@cf/zai-org/glm-4.7-flash",
    ///                "@cf/meta/llama-3.1-8b-instruct-fast",
    ///                "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///                "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///                "@cf/qwen/qwen3-30b-a3b-fp8",
    ///                "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///                "@cf/moonshotai/kimi-k2-instruct",
    ///                "@cf/google/gemma-3-12b-it",
    ///                "anthropic/claude-3-7-sonnet",
    ///                "anthropic/claude-sonnet-4",
    ///                "anthropic/claude-opus-4",
    ///                "anthropic/claude-3-5-haiku",
    ///                "cerebras/qwen-3-235b-a22b-instruct",
    ///                "cerebras/qwen-3-235b-a22b-thinking",
    ///                "cerebras/llama-3.3-70b",
    ///                "cerebras/llama-4-maverick-17b-128e-instruct",
    ///                "cerebras/llama-4-scout-17b-16e-instruct",
    ///                "cerebras/gpt-oss-120b",
    ///                "google-ai-studio/gemini-2.5-flash",
    ///                "google-ai-studio/gemini-2.5-pro",
    ///                "grok/grok-4",
    ///                "groq/llama-3.3-70b-versatile",
    ///                "groq/llama-3.1-8b-instant",
    ///                "openai/gpt-5",
    ///                "openai/gpt-5-mini",
    ///                "openai/gpt-5-nano"
    ///              ]
    ///            },
    ///            {
    ///              "type": "string",
    ///              "enum": [
    ///                ""
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        "rewrite_prompt": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    },
    ///    "reranking": {
    ///      "type": "object",
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "match_threshold": {
    ///          "type": "number",
    ///          "maximum": 1.0,
    ///          "minimum": 0.0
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
    ///    "retrieval": {
    ///      "type": "object",
    ///      "properties": {
    ///        "context_expansion": {
    ///          "type": "integer",
    ///          "maximum": 3.0,
    ///          "minimum": 0.0
    ///        },
    ///        "filters": {
    ///          "type": "object",
    ///          "additionalProperties": true
    ///        },
    ///        "fusion_method": {
    ///          "type": "string",
    ///          "enum": [
    ///            "max",
    ///            "rrf"
    ///          ]
    ///        },
    ///        "keyword_match_mode": {
    ///          "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///          "type": "string",
    ///          "enum": [
    ///            "exact_match",
    ///            "fuzzy_match"
    ///          ]
    ///        },
    ///        "match_threshold": {
    ///          "type": "number",
    ///          "maximum": 1.0,
    ///          "minimum": 0.0
    ///        },
    ///        "max_num_results": {
    ///          "type": "integer",
    ///          "maximum": 50.0,
    ///          "minimum": 1.0
    ///        },
    ///        "retrieval_type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "vector",
    ///            "keyword",
    ///            "hybrid"
    ///          ]
    ///        },
    ///        "return_on_failure": {
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceSearchBodyAiSearchOptions {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub query_rewrite:
            ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsQueryRewrite>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking: ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsReranking>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retrieval: ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsRetrieval>,
    }

    impl ::std::default::Default for AiSearchInstanceSearchBodyAiSearchOptions {
        fn default() -> Self {
            Self {
                query_rewrite: Default::default(),
                reranking: Default::default(),
                retrieval: Default::default(),
            }
        }
    }

    impl AiSearchInstanceSearchBodyAiSearchOptions {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBodyAiSearchOptions {
            Default::default()
        }
    }

    ///`AiSearchInstanceSearchBodyAiSearchOptionsQueryRewrite`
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
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///    "rewrite_prompt": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceSearchBodyAiSearchOptionsQueryRewrite {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model:
            ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_prompt: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for AiSearchInstanceSearchBodyAiSearchOptionsQueryRewrite {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                model: Default::default(),
                rewrite_prompt: Default::default(),
            }
        }
    }

    impl AiSearchInstanceSearchBodyAiSearchOptionsQueryRewrite {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBodyAiSearchOptionsQueryRewrite {
            Default::default()
        }
    }

    ///`AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    pub struct AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<
            AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModelSubtype0,
        >,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<
            AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModelSubtype1,
        >,
    }

    impl ::std::default::Default for AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModel {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBodyAiSearchOptionsQueryRewriteModel {
            Default::default()
        }
    }

    ///`AiSearchInstanceSearchBodyAiSearchOptionsReranking`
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
    ///    "match_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0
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
    pub struct AiSearchInstanceSearchBodyAiSearchOptionsReranking {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub match_threshold: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsRerankingModel>,
    }

    impl ::std::default::Default for AiSearchInstanceSearchBodyAiSearchOptionsReranking {
        fn default() -> Self {
            Self {
                enabled: Default::default(),
                match_threshold: Default::default(),
                model: Default::default(),
            }
        }
    }

    impl AiSearchInstanceSearchBodyAiSearchOptionsReranking {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBodyAiSearchOptionsReranking {
            Default::default()
        }
    }

    ///`AiSearchInstanceSearchBodyAiSearchOptionsRerankingModel`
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
    pub struct AiSearchInstanceSearchBodyAiSearchOptionsRerankingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0:
            ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsRerankingModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1:
            ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsRerankingModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchInstanceSearchBodyAiSearchOptionsRerankingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchInstanceSearchBodyAiSearchOptionsRerankingModel {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBodyAiSearchOptionsRerankingModel {
            Default::default()
        }
    }

    ///`AiSearchInstanceSearchBodyAiSearchOptionsRetrieval`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "context_expansion": {
    ///      "type": "integer",
    ///      "maximum": 3.0,
    ///      "minimum": 0.0
    ///    },
    ///    "filters": {
    ///      "type": "object",
    ///      "additionalProperties": true
    ///    },
    ///    "fusion_method": {
    ///      "type": "string",
    ///      "enum": [
    ///        "max",
    ///        "rrf"
    ///      ]
    ///    },
    ///    "keyword_match_mode": {
    ///      "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///      "type": "string",
    ///      "enum": [
    ///        "exact_match",
    ///        "fuzzy_match"
    ///      ]
    ///    },
    ///    "match_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0
    ///    },
    ///    "max_num_results": {
    ///      "type": "integer",
    ///      "maximum": 50.0,
    ///      "minimum": 1.0
    ///    },
    ///    "retrieval_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "vector",
    ///        "keyword",
    ///        "hybrid"
    ///      ]
    ///    },
    ///    "return_on_failure": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceSearchBodyAiSearchOptionsRetrieval {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_expansion: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub filters: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fusion_method:
            ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsRetrievalFusionMethod>,
        ///Controls how keyword search terms are matched. exact_match requires
        /// all terms to appear (AND); fuzzy_match returns results containing
        /// any term (OR). Defaults to exact_match.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub keyword_match_mode: ::std::option::Option<
            AiSearchInstanceSearchBodyAiSearchOptionsRetrievalKeywordMatchMode,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub match_threshold: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub max_num_results: ::std::option::Option<::std::num::NonZeroU64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retrieval_type:
            ::std::option::Option<AiSearchInstanceSearchBodyAiSearchOptionsRetrievalRetrievalType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub return_on_failure: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchInstanceSearchBodyAiSearchOptionsRetrieval {
        fn default() -> Self {
            Self {
                context_expansion: Default::default(),
                filters: Default::default(),
                fusion_method: Default::default(),
                keyword_match_mode: Default::default(),
                match_threshold: Default::default(),
                max_num_results: Default::default(),
                retrieval_type: Default::default(),
                return_on_failure: Default::default(),
            }
        }
    }

    impl AiSearchInstanceSearchBodyAiSearchOptionsRetrieval {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBodyAiSearchOptionsRetrieval {
            Default::default()
        }
    }

    ///`AiSearchInstanceSearchBodyMessagesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "content",
    ///    "role"
    ///  ],
    ///  "properties": {
    ///    "content": {},
    ///    "role": {
    ///      "type": "string",
    ///      "enum": [
    ///        "system",
    ///        "developer",
    ///        "user",
    ///        "assistant",
    ///        "tool"
    ///      ]
    ///    }
    ///  },
    ///  "additionalProperties": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceSearchBodyMessagesItem {
        pub content: ::serde_json::Value,
        pub role: AiSearchInstanceSearchBodyMessagesItemRole,
    }

    impl AiSearchInstanceSearchBodyMessagesItem {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSearchBodyMessagesItem {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceSearchId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceSearchId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceSearchId> for ::std::string::String {
        fn from(value: AiSearchInstanceSearchId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceSearchId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceSearchId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceSearchId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceSearchId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceSearchId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchInstanceSyncItemBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "next_action"
    ///  ],
    ///  "properties": {
    ///    "next_action": {
    ///      "type": "string",
    ///      "enum": [
    ///        "INDEX"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchInstanceSyncItemBody {
        pub next_action: AiSearchInstanceSyncItemBodyNextAction,
    }

    impl AiSearchInstanceSyncItemBody {
        pub fn builder() -> crate::ai::builder::AiSearchInstanceSyncItemBody {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchInstanceSyncItemId(::std::string::String);

    impl ::std::ops::Deref for AiSearchInstanceSyncItemId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchInstanceSyncItemId> for ::std::string::String {
        fn from(value: AiSearchInstanceSyncItemId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchInstanceSyncItemId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchInstanceSyncItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchInstanceSyncItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchInstanceSyncItemId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchInstanceSyncItemId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchStatsId(::std::string::String);

    impl ::std::ops::Deref for AiSearchStatsId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchStatsId> for ::std::string::String {
        fn from(value: AiSearchStatsId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchStatsId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchStatsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchStatsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchStatsId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchStatsId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchUpdateInstancesBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "ai_gateway_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "ai_search_model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "cache": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_threshold": {
    ///      "type": "string",
    ///      "enum": [
    ///        "super_strict_match",
    ///        "close_enough",
    ///        "flexible_friend",
    ///        "anything_goes"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "chunk": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "chunk_overlap": {
    ///      "type": "integer",
    ///      "maximum": 30.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "chunk_size": {
    ///      "type": "integer",
    ///      "minimum": 64.0,
    ///      "x-auditable": true
    ///    },
    ///    "custom_metadata": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "data_type",
    ///          "field_name"
    ///        ],
    ///        "properties": {
    ///          "data_type": {
    ///            "type": "string",
    ///            "enum": [
    ///              "text",
    ///              "number",
    ///              "boolean"
    ///            ]
    ///          },
    ///          "field_name": {
    ///            "type": "string",
    ///            "maxLength": 64,
    ///            "minLength": 1
    ///          }
    ///        }
    ///      },
    ///      "maxItems": 5,
    ///      "x-auditable": true
    ///    },
    ///    "embedding_model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/qwen/qwen3-embedding-0.6b",
    ///            "@cf/baai/bge-m3",
    ///            "@cf/baai/bge-large-en-v1.5",
    ///            "@cf/google/embeddinggemma-300m",
    ///            "google-ai-studio/gemini-embedding-001",
    ///            "openai/text-embedding-3-small",
    ///            "openai/text-embedding-3-large"
    ///          ]
    ///        },
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            ""
    ///          ]
    ///        }
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "fusion_method": {
    ///      "type": "string",
    ///      "enum": [
    ///        "max",
    ///        "rrf"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "hybrid_search_enabled": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "max_num_results": {
    ///      "type": "integer",
    ///      "maximum": 50.0,
    ///      "minimum": 1.0,
    ///      "x-auditable": true
    ///    },
    ///    "metadata": {
    ///      "type": "object",
    ///      "properties": {
    ///        "created_from_aisearch_wizard": {
    ///          "type": "boolean"
    ///        },
    ///        "worker_domain": {
    ///          "type": "string"
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "paused": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "public_endpoint_params": {
    ///      "type": "object",
    ///      "properties": {
    ///        "authorized_hosts": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "chat_completions_endpoint": {
    ///          "type": "object",
    ///          "properties": {
    ///            "disabled": {
    ///              "description": "Disable chat completions endpoint for this
    /// public endpoint",
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        },
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "mcp": {
    ///          "type": "object",
    ///          "properties": {
    ///            "description": {
    ///              "type": "string"
    ///            },
    ///            "disabled": {
    ///              "description": "Disable MCP endpoint for this public
    /// endpoint",
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        },
    ///        "rate_limit": {
    ///          "type": "object",
    ///          "properties": {
    ///            "period_ms": {
    ///              "type": "integer",
    ///              "maximum": 3600000.0,
    ///              "minimum": 60000.0
    ///            },
    ///            "requests": {
    ///              "type": "integer",
    ///              "minimum": 1.0
    ///            },
    ///            "technique": {
    ///              "type": "string",
    ///              "enum": [
    ///                "fixed",
    ///                "sliding"
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        "search_endpoint": {
    ///          "type": "object",
    ///          "properties": {
    ///            "disabled": {
    ///              "description": "Disable search endpoint for this public
    /// endpoint",
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "reranking": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "reranking_model": {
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
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "retrieval_options": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "properties": {
    ///        "keyword_match_mode": {
    ///          "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///          "type": "string",
    ///          "enum": [
    ///            "exact_match",
    ///            "fuzzy_match"
    ///          ]
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "rewrite_model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "rewrite_query": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "score_threshold": {
    ///      "type": "number",
    ///      "maximum": 1.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "source_params": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "properties": {
    ///        "exclude_items": {
    ///          "description": "List of path patterns to exclude. Uses
    /// micromatch glob syntax: * matches within a path segment, ** matches
    /// across path segments (e.g., /admin/** matches /admin/users and
    /// /admin/settings/advanced)",
    ///          "examples": [
    ///            [
    ///              "/admin/**",
    ///              "/private/**",
    ///              "**\\temp\\**"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string",
    ///            "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///          },
    ///          "maxItems": 10
    ///        },
    ///        "include_items": {
    ///          "description": "List of path patterns to include. Uses
    /// micromatch glob syntax: * matches within a path segment, ** matches
    /// across path segments (e.g., /blog/** matches /blog/post and
    /// /blog/2024/post)",
    ///          "examples": [
    ///            [
    ///              "/blog/**",
    ///              "/docs/**/*.html",
    ///              "**\\blog\\**.html"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string",
    ///            "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///          },
    ///          "maxItems": 10
    ///        },
    ///        "prefix": {
    ///          "type": "string"
    ///        },
    ///        "r2_jurisdiction": {
    ///          "type": "string"
    ///        },
    ///        "web_crawler": {
    ///          "type": "object",
    ///          "properties": {
    ///            "parse_options": {
    ///              "type": "object",
    ///              "properties": {
    ///                "include_headers": {
    ///                  "type": "object",
    ///                  "additionalProperties": {
    ///                    "type": "string",
    ///                    "maxLength": 8192
    ///                  }
    ///                },
    ///                "include_images": {
    ///                  "type": "boolean"
    ///                },
    ///                "specific_sitemaps": {
    ///                  "description": "List of specific sitemap URLs to use
    /// for crawling. Only valid when parse_type is 'sitemap'.",
    ///                  "examples": [
    ///                    [
    ///                      "https://example.com/sitemap.xml",
    ///                      "https://example.com/blog-sitemap.xml"
    ///                    ]
    ///                  ],
    ///                  "type": "array",
    ///                  "items": {
    ///                    "type": "string",
    ///                    "format": "uri"
    ///                  },
    ///                  "maxItems": 10
    ///                },
    ///                "use_browser_rendering": {
    ///                  "type": "boolean"
    ///                }
    ///              }
    ///            },
    ///            "parse_type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "sitemap",
    ///                "feed-rss"
    ///              ]
    ///            },
    ///            "store_options": {
    ///              "type": "object",
    ///              "required": [
    ///                "storage_id"
    ///              ],
    ///              "properties": {
    ///                "r2_jurisdiction": {
    ///                  "type": "string"
    ///                },
    ///                "storage_id": {
    ///                  "type": "string"
    ///                },
    ///                "storage_type": {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "r2"
    ///                  ]
    ///                }
    ///              }
    ///            }
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "summarization": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "summarization_model": {
    ///      "anyOf": [
    ///        {
    ///          "type": "string",
    ///          "enum": [
    ///            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
    ///            "@cf/zai-org/glm-4.7-flash",
    ///            "@cf/meta/llama-3.1-8b-instruct-fast",
    ///            "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///            "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///            "@cf/qwen/qwen3-30b-a3b-fp8",
    ///            "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///            "@cf/moonshotai/kimi-k2-instruct",
    ///            "@cf/google/gemma-3-12b-it",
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
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "system_prompt_ai_search": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "system_prompt_index_summarization": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "system_prompt_rewrite_query": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "token_id": {
    ///      "type": "string",
    ///      "format": "uuid",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_gateway_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_search_model: ::std::option::Option<AiSearchUpdateInstancesBodyAiSearchModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cache: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cache_threshold: ::std::option::Option<AiSearchUpdateInstancesBodyCacheThreshold>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chunk: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chunk_overlap: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chunk_size: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub custom_metadata: ::std::vec::Vec<AiSearchUpdateInstancesBodyCustomMetadataItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub embedding_model: ::std::option::Option<AiSearchUpdateInstancesBodyEmbeddingModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fusion_method: ::std::option::Option<AiSearchUpdateInstancesBodyFusionMethod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub hybrid_search_enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub max_num_results: ::std::option::Option<::std::num::NonZeroU64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub metadata: ::std::option::Option<AiSearchUpdateInstancesBodyMetadata>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_endpoint_params:
            ::std::option::Option<AiSearchUpdateInstancesBodyPublicEndpointParams>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reranking_model: ::std::option::Option<AiSearchUpdateInstancesBodyRerankingModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retrieval_options: ::std::option::Option<AiSearchUpdateInstancesBodyRetrievalOptions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_model: ::std::option::Option<AiSearchUpdateInstancesBodyRewriteModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_query: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub score_threshold: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source_params: ::std::option::Option<AiSearchUpdateInstancesBodySourceParams>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub summarization: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub summarization_model:
            ::std::option::Option<AiSearchUpdateInstancesBodySummarizationModel>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub system_prompt_ai_search: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub system_prompt_index_summarization: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub system_prompt_rewrite_query: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub token_id: ::std::option::Option<::uuid::Uuid>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBody {
        fn default() -> Self {
            Self {
                ai_gateway_id: Default::default(),
                ai_search_model: Default::default(),
                cache: Default::default(),
                cache_threshold: Default::default(),
                chunk: Default::default(),
                chunk_overlap: Default::default(),
                chunk_size: Default::default(),
                custom_metadata: Default::default(),
                embedding_model: Default::default(),
                fusion_method: Default::default(),
                hybrid_search_enabled: Default::default(),
                max_num_results: Default::default(),
                metadata: Default::default(),
                paused: Default::default(),
                public_endpoint_params: Default::default(),
                reranking: Default::default(),
                reranking_model: Default::default(),
                retrieval_options: Default::default(),
                rewrite_model: Default::default(),
                rewrite_query: Default::default(),
                score_threshold: Default::default(),
                source_params: Default::default(),
                summarization: Default::default(),
                summarization_model: Default::default(),
                system_prompt_ai_search: Default::default(),
                system_prompt_index_summarization: Default::default(),
                system_prompt_rewrite_query: Default::default(),
                token_id: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBody {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBody {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyAiSearchModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyAiSearchModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchUpdateInstancesBodyAiSearchModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchUpdateInstancesBodyAiSearchModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyAiSearchModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyAiSearchModel {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyAiSearchModel {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyCustomMetadataItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "data_type",
    ///    "field_name"
    ///  ],
    ///  "properties": {
    ///    "data_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "text",
    ///        "number",
    ///        "boolean"
    ///      ]
    ///    },
    ///    "field_name": {
    ///      "type": "string",
    ///      "maxLength": 64,
    ///      "minLength": 1
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyCustomMetadataItem {
        pub data_type: AiSearchUpdateInstancesBodyCustomMetadataItemDataType,
        pub field_name: AiSearchUpdateInstancesBodyCustomMetadataItemFieldName,
    }

    impl AiSearchUpdateInstancesBodyCustomMetadataItem {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyCustomMetadataItem {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyCustomMetadataItemFieldName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchUpdateInstancesBodyCustomMetadataItemFieldName(::std::string::String);

    impl ::std::ops::Deref for AiSearchUpdateInstancesBodyCustomMetadataItemFieldName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchUpdateInstancesBodyCustomMetadataItemFieldName>
        for ::std::string::String
    {
        fn from(value: AiSearchUpdateInstancesBodyCustomMetadataItemFieldName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchUpdateInstancesBodyCustomMetadataItemFieldName {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AiSearchUpdateInstancesBodyCustomMetadataItemFieldName {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchUpdateInstancesBodyCustomMetadataItemFieldName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchUpdateInstancesBodyEmbeddingModel`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        "@cf/qwen/qwen3-embedding-0.6b",
    ///        "@cf/baai/bge-m3",
    ///        "@cf/baai/bge-large-en-v1.5",
    ///        "@cf/google/embeddinggemma-300m",
    ///        "google-ai-studio/gemini-embedding-001",
    ///        "openai/text-embedding-3-small",
    ///        "openai/text-embedding-3-large"
    ///      ]
    ///    },
    ///    {
    ///      "type": "string",
    ///      "enum": [
    ///        ""
    ///      ]
    ///    }
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyEmbeddingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchUpdateInstancesBodyEmbeddingModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchUpdateInstancesBodyEmbeddingModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyEmbeddingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyEmbeddingModel {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyEmbeddingModel {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyMetadata`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created_from_aisearch_wizard": {
    ///      "type": "boolean"
    ///    },
    ///    "worker_domain": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyMetadata {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_from_aisearch_wizard: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub worker_domain: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyMetadata {
        fn default() -> Self {
            Self {
                created_from_aisearch_wizard: Default::default(),
                worker_domain: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyMetadata {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyMetadata {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyPublicEndpointParams`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "authorized_hosts": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "chat_completions_endpoint": {
    ///      "type": "object",
    ///      "properties": {
    ///        "disabled": {
    ///          "description": "Disable chat completions endpoint for this
    /// public endpoint",
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "mcp": {
    ///      "type": "object",
    ///      "properties": {
    ///        "description": {
    ///          "type": "string"
    ///        },
    ///        "disabled": {
    ///          "description": "Disable MCP endpoint for this public endpoint",
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    },
    ///    "rate_limit": {
    ///      "type": "object",
    ///      "properties": {
    ///        "period_ms": {
    ///          "type": "integer",
    ///          "maximum": 3600000.0,
    ///          "minimum": 60000.0
    ///        },
    ///        "requests": {
    ///          "type": "integer",
    ///          "minimum": 1.0
    ///        },
    ///        "technique": {
    ///          "type": "string",
    ///          "enum": [
    ///            "fixed",
    ///            "sliding"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    "search_endpoint": {
    ///      "type": "object",
    ///      "properties": {
    ///        "disabled": {
    ///          "description": "Disable search endpoint for this public
    /// endpoint",
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyPublicEndpointParams {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub authorized_hosts: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub chat_completions_endpoint: ::std::option::Option<
            AiSearchUpdateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mcp: ::std::option::Option<AiSearchUpdateInstancesBodyPublicEndpointParamsMcp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rate_limit:
            ::std::option::Option<AiSearchUpdateInstancesBodyPublicEndpointParamsRateLimit>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub search_endpoint:
            ::std::option::Option<AiSearchUpdateInstancesBodyPublicEndpointParamsSearchEndpoint>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyPublicEndpointParams {
        fn default() -> Self {
            Self {
                authorized_hosts: Default::default(),
                chat_completions_endpoint: Default::default(),
                enabled: Default::default(),
                mcp: Default::default(),
                rate_limit: Default::default(),
                search_endpoint: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyPublicEndpointParams {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyPublicEndpointParams {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "disabled": {
    ///      "description": "Disable chat completions endpoint for this public
    /// endpoint",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint {
        ///Disable chat completions endpoint for this public endpoint
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<bool>,
    }

    impl AiSearchUpdateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint {
        pub fn builder(
        ) -> crate::ai::builder::AiSearchUpdateInstancesBodyPublicEndpointParamsChatCompletionsEndpoint
        {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyPublicEndpointParamsMcp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "disabled": {
    ///      "description": "Disable MCP endpoint for this public endpoint",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyPublicEndpointParamsMcp {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Disable MCP endpoint for this public endpoint
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyPublicEndpointParamsMcp {
        fn default() -> Self {
            Self {
                description: Default::default(),
                disabled: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyPublicEndpointParamsMcp {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyPublicEndpointParamsMcp {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyPublicEndpointParamsRateLimit`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "period_ms": {
    ///      "type": "integer",
    ///      "maximum": 3600000.0,
    ///      "minimum": 60000.0
    ///    },
    ///    "requests": {
    ///      "type": "integer",
    ///      "minimum": 1.0
    ///    },
    ///    "technique": {
    ///      "type": "string",
    ///      "enum": [
    ///        "fixed",
    ///        "sliding"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyPublicEndpointParamsRateLimit {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub period_ms: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub requests: ::std::option::Option<::std::num::NonZeroU64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub technique: ::std::option::Option<
            AiSearchUpdateInstancesBodyPublicEndpointParamsRateLimitTechnique,
        >,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyPublicEndpointParamsRateLimit {
        fn default() -> Self {
            Self {
                period_ms: Default::default(),
                requests: Default::default(),
                technique: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyPublicEndpointParamsRateLimit {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyPublicEndpointParamsRateLimit {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyPublicEndpointParamsSearchEndpoint`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "disabled": {
    ///      "description": "Disable search endpoint for this public endpoint",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyPublicEndpointParamsSearchEndpoint {
        ///Disable search endpoint for this public endpoint
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyPublicEndpointParamsSearchEndpoint {
        fn default() -> Self {
            Self {
                disabled: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyPublicEndpointParamsSearchEndpoint {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyPublicEndpointParamsSearchEndpoint {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyRerankingModel`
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
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyRerankingModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchUpdateInstancesBodyRerankingModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchUpdateInstancesBodyRerankingModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyRerankingModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyRerankingModel {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyRerankingModel {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyRetrievalOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "keyword_match_mode": {
    ///      "description": "Controls how keyword search terms are matched.
    /// exact_match requires all terms to appear (AND); fuzzy_match returns
    /// results containing any term (OR). Defaults to exact_match.",
    ///      "type": "string",
    ///      "enum": [
    ///        "exact_match",
    ///        "fuzzy_match"
    ///      ]
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyRetrievalOptions {
        ///Controls how keyword search terms are matched. exact_match requires
        /// all terms to appear (AND); fuzzy_match returns results containing
        /// any term (OR). Defaults to exact_match.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub keyword_match_mode:
            ::std::option::Option<AiSearchUpdateInstancesBodyRetrievalOptionsKeywordMatchMode>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyRetrievalOptions {
        fn default() -> Self {
            Self {
                keyword_match_mode: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyRetrievalOptions {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyRetrievalOptions {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodyRewriteModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodyRewriteModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchUpdateInstancesBodyRewriteModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchUpdateInstancesBodyRewriteModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodyRewriteModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodyRewriteModel {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodyRewriteModel {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodySourceParams`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "exclude_items": {
    ///      "description": "List of path patterns to exclude. Uses micromatch
    /// glob syntax: * matches within a path segment, ** matches across path
    /// segments (e.g., /admin/** matches /admin/users and
    /// /admin/settings/advanced)",
    ///      "examples": [
    ///        [
    ///          "/admin/**",
    ///          "/private/**",
    ///          "**\\temp\\**"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///      },
    ///      "maxItems": 10
    ///    },
    ///    "include_items": {
    ///      "description": "List of path patterns to include. Uses micromatch
    /// glob syntax: * matches within a path segment, ** matches across path
    /// segments (e.g., /blog/** matches /blog/post and /blog/2024/post)",
    ///      "examples": [
    ///        [
    ///          "/blog/**",
    ///          "/docs/**/*.html",
    ///          "**\\blog\\**.html"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///      },
    ///      "maxItems": 10
    ///    },
    ///    "prefix": {
    ///      "type": "string"
    ///    },
    ///    "r2_jurisdiction": {
    ///      "type": "string"
    ///    },
    ///    "web_crawler": {
    ///      "type": "object",
    ///      "properties": {
    ///        "parse_options": {
    ///          "type": "object",
    ///          "properties": {
    ///            "include_headers": {
    ///              "type": "object",
    ///              "additionalProperties": {
    ///                "type": "string",
    ///                "maxLength": 8192
    ///              }
    ///            },
    ///            "include_images": {
    ///              "type": "boolean"
    ///            },
    ///            "specific_sitemaps": {
    ///              "description": "List of specific sitemap URLs to use for
    /// crawling. Only valid when parse_type is 'sitemap'.",
    ///              "examples": [
    ///                [
    ///                  "https://example.com/sitemap.xml",
    ///                  "https://example.com/blog-sitemap.xml"
    ///                ]
    ///              ],
    ///              "type": "array",
    ///              "items": {
    ///                "type": "string",
    ///                "format": "uri"
    ///              },
    ///              "maxItems": 10
    ///            },
    ///            "use_browser_rendering": {
    ///              "type": "boolean"
    ///            }
    ///          }
    ///        },
    ///        "parse_type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "sitemap",
    ///            "feed-rss"
    ///          ]
    ///        },
    ///        "store_options": {
    ///          "type": "object",
    ///          "required": [
    ///            "storage_id"
    ///          ],
    ///          "properties": {
    ///            "r2_jurisdiction": {
    ///              "type": "string"
    ///            },
    ///            "storage_id": {
    ///              "type": "string"
    ///            },
    ///            "storage_type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "r2"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodySourceParams {
        ///List of path patterns to exclude. Uses micromatch glob syntax: *
        /// matches within a path segment, ** matches across path segments
        /// (e.g., /admin/** matches /admin/users and /admin/settings/advanced)
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub exclude_items: ::std::vec::Vec<AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem>,
        ///List of path patterns to include. Uses micromatch glob syntax: *
        /// matches within a path segment, ** matches across path segments
        /// (e.g., /blog/** matches /blog/post and /blog/2024/post)
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub include_items: ::std::vec::Vec<AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub prefix: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub r2_jurisdiction: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub web_crawler: ::std::option::Option<AiSearchUpdateInstancesBodySourceParamsWebCrawler>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodySourceParams {
        fn default() -> Self {
            Self {
                exclude_items: Default::default(),
                include_items: Default::default(),
                prefix: Default::default(),
                r2_jurisdiction: Default::default(),
                web_crawler: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodySourceParams {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodySourceParams {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem(::std::string::String);

    impl ::std::ops::Deref for AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem>
        for ::std::string::String
    {
        fn from(value: AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchUpdateInstancesBodySourceParamsExcludeItemsItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "pattern": "^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem(::std::string::String);

    impl ::std::ops::Deref for AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem>
        for ::std::string::String
    {
        fn from(value: AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[*/\\\\]?[\\w\\-/.\\\\?*:=&%]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchUpdateInstancesBodySourceParamsIncludeItemsItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchUpdateInstancesBodySourceParamsWebCrawler`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "parse_options": {
    ///      "type": "object",
    ///      "properties": {
    ///        "include_headers": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "string",
    ///            "maxLength": 8192
    ///          }
    ///        },
    ///        "include_images": {
    ///          "type": "boolean"
    ///        },
    ///        "specific_sitemaps": {
    ///          "description": "List of specific sitemap URLs to use for
    /// crawling. Only valid when parse_type is 'sitemap'.",
    ///          "examples": [
    ///            [
    ///              "https://example.com/sitemap.xml",
    ///              "https://example.com/blog-sitemap.xml"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string",
    ///            "format": "uri"
    ///          },
    ///          "maxItems": 10
    ///        },
    ///        "use_browser_rendering": {
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    },
    ///    "parse_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "sitemap",
    ///        "feed-rss"
    ///      ]
    ///    },
    ///    "store_options": {
    ///      "type": "object",
    ///      "required": [
    ///        "storage_id"
    ///      ],
    ///      "properties": {
    ///        "r2_jurisdiction": {
    ///          "type": "string"
    ///        },
    ///        "storage_id": {
    ///          "type": "string"
    ///        },
    ///        "storage_type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "r2"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodySourceParamsWebCrawler {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub parse_options:
            ::std::option::Option<AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub parse_type:
            ::std::option::Option<AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub store_options:
            ::std::option::Option<AiSearchUpdateInstancesBodySourceParamsWebCrawlerStoreOptions>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodySourceParamsWebCrawler {
        fn default() -> Self {
            Self {
                parse_options: Default::default(),
                parse_type: Default::default(),
                store_options: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodySourceParamsWebCrawler {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodySourceParamsWebCrawler {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "include_headers": {
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "type": "string",
    ///        "maxLength": 8192
    ///      }
    ///    },
    ///    "include_images": {
    ///      "type": "boolean"
    ///    },
    ///    "specific_sitemaps": {
    ///      "description": "List of specific sitemap URLs to use for crawling.
    /// Only valid when parse_type is 'sitemap'.",
    ///      "examples": [
    ///        [
    ///          "https://example.com/sitemap.xml",
    ///          "https://example.com/blog-sitemap.xml"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uri"
    ///      },
    ///      "maxItems": 10
    ///    },
    ///    "use_browser_rendering": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptions {
        #[serde(
            default,
            skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
        )]
        pub include_headers: ::std::collections::HashMap<
            ::std::string::String,
            AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptionsIncludeHeadersValue,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub include_images: ::std::option::Option<bool>,
        ///List of specific sitemap URLs to use for crawling. Only valid when
        /// parse_type is 'sitemap'.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub specific_sitemaps: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub use_browser_rendering: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptions {
        fn default() -> Self {
            Self {
                include_headers: Default::default(),
                include_images: Default::default(),
                specific_sitemaps: Default::default(),
                use_browser_rendering: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptions {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptions {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptionsIncludeHeadersValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 8192
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchUpdateInstancesBodySourceParamsWebCrawlerParseOptionsIncludeHeadersValue(
        ::std::string::String,
    );

    ///`AiSearchUpdateInstancesBodySourceParamsWebCrawlerStoreOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "storage_id"
    ///  ],
    ///  "properties": {
    ///    "r2_jurisdiction": {
    ///      "type": "string"
    ///    },
    ///    "storage_id": {
    ///      "type": "string"
    ///    },
    ///    "storage_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "r2"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodySourceParamsWebCrawlerStoreOptions {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub r2_jurisdiction: ::std::option::Option<::std::string::String>,
        pub storage_id: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub storage_type: ::std::option::Option<
            AiSearchUpdateInstancesBodySourceParamsWebCrawlerStoreOptionsStorageType,
        >,
    }

    impl AiSearchUpdateInstancesBodySourceParamsWebCrawlerStoreOptions {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodySourceParamsWebCrawlerStoreOptions {
            Default::default()
        }
    }

    ///`AiSearchUpdateInstancesBodySummarizationModel`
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
    ///        "@cf/zai-org/glm-4.7-flash",
    ///        "@cf/meta/llama-3.1-8b-instruct-fast",
    ///        "@cf/meta/llama-3.1-8b-instruct-fp8",
    ///        "@cf/meta/llama-4-scout-17b-16e-instruct",
    ///        "@cf/qwen/qwen3-30b-a3b-fp8",
    ///        "@cf/deepseek-ai/deepseek-r1-distill-qwen-32b",
    ///        "@cf/moonshotai/kimi-k2-instruct",
    ///        "@cf/google/gemma-3-12b-it",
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
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AiSearchUpdateInstancesBodySummarizationModel {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<AiSearchUpdateInstancesBodySummarizationModelSubtype0>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<AiSearchUpdateInstancesBodySummarizationModelSubtype1>,
    }

    impl ::std::default::Default for AiSearchUpdateInstancesBodySummarizationModel {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl AiSearchUpdateInstancesBodySummarizationModel {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateInstancesBodySummarizationModel {
            Default::default()
        }
    }

    ///Use your AI Search ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Use your AI Search ID.",
    ///  "examples": [
    ///    "my-ai-search"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AiSearchUpdateInstancesId(::std::string::String);

    impl ::std::ops::Deref for AiSearchUpdateInstancesId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AiSearchUpdateInstancesId> for ::std::string::String {
        fn from(value: AiSearchUpdateInstancesId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AiSearchUpdateInstancesId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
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

    impl ::std::convert::TryFrom<&str> for AiSearchUpdateInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AiSearchUpdateInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AiSearchUpdateInstancesId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AiSearchUpdateInstancesId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AiSearchUpdateTokensBody`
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
    pub struct AiSearchUpdateTokensBody {
        pub cf_api_id: ::std::string::String,
        pub cf_api_key: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub legacy: ::std::option::Option<bool>,
        pub name: ::std::string::String,
    }

    impl AiSearchUpdateTokensBody {
        pub fn builder() -> crate::ai::builder::AiSearchUpdateTokensBody {
            Default::default()
        }
    }

    ///`AigConfigCreateDatasetBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enable",
    ///    "filters",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "enable": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "filters": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "key",
    ///          "operator",
    ///          "value"
    ///        ],
    ///        "properties": {
    ///          "key": {
    ///            "type": "string",
    ///            "enum": [
    ///              "created_at",
    ///              "request_content_type",
    ///              "response_content_type",
    ///              "success",
    ///              "cached",
    ///              "provider",
    ///              "model",
    ///              "cost",
    ///              "tokens",
    ///              "tokens_in",
    ///              "tokens_out",
    ///              "duration",
    ///              "feedback"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "operator": {
    ///            "type": "string",
    ///            "enum": [
    ///              "eq",
    ///              "contains",
    ///              "lt",
    ///              "gt"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "value": {
    ///            "type": "array",
    ///            "items": {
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
    ///            },
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      }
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
    pub struct AigConfigCreateDatasetBody {
        pub enable: bool,
        pub filters: ::std::vec::Vec<AigConfigCreateDatasetBodyFiltersItem>,
        pub name: ::std::string::String,
    }

    impl AigConfigCreateDatasetBody {
        pub fn builder() -> crate::ai::builder::AigConfigCreateDatasetBody {
            Default::default()
        }
    }

    ///`AigConfigCreateDatasetBodyFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": "string"
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      },
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateDatasetBodyFiltersItem {
        pub key: AigConfigCreateDatasetBodyFiltersItemKey,
        pub operator: AigConfigCreateDatasetBodyFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigCreateDatasetBodyFiltersItemValueItem>,
    }

    impl AigConfigCreateDatasetBodyFiltersItem {
        pub fn builder() -> crate::ai::builder::AigConfigCreateDatasetBodyFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigCreateDatasetBodyFiltersItemValueItem`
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
    pub enum AigConfigCreateDatasetBodyFiltersItemValueItem {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AigConfigCreateDatasetBodyFiltersItemValueItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AigConfigCreateDatasetBodyFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigCreateDatasetBodyFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigCreateDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateDatasetGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigCreateDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateEvaluationsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dataset_ids",
    ///    "evaluation_type_ids",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "dataset_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "maxItems": 5,
    ///      "minItems": 1
    ///    },
    ///    "evaluation_type_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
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
    pub struct AigConfigCreateEvaluationsBody {
        pub dataset_ids: ::std::vec::Vec<::std::string::String>,
        pub evaluation_type_ids: ::std::vec::Vec<::std::string::String>,
        pub name: ::std::string::String,
    }

    impl AigConfigCreateEvaluationsBody {
        pub fn builder() -> crate::ai::builder::AigConfigCreateEvaluationsBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigCreateEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateEvaluationsGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigCreateEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateGatewayBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "cache_invalidate_on_update",
    ///    "cache_ttl",
    ///    "collect_logs",
    ///    "id",
    ///    "rate_limiting_interval",
    ///    "rate_limiting_limit",
    ///    "rate_limiting_technique"
    ///  ],
    ///  "properties": {
    ///    "authentication": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_invalidate_on_update": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_ttl": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "collect_logs": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "id": {
    ///      "description": "gateway id",
    ///      "examples": [
    ///        "my-gateway"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 64,
    ///      "minLength": 1,
    ///      "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///      "x-auditable": true
    ///    },
    ///    "is_default": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "log_management": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "maximum": 10000000.0,
    ///      "minimum": 10000.0,
    ///      "x-auditable": true
    ///    },
    ///    "log_management_strategy": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        "STOP_INSERTING",
    ///        "DELETE_OLDEST"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "logpush": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "logpush_public_key": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "minLength": 16,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_interval": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_limit": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_technique": {
    ///      "type": "string",
    ///      "enum": [
    ///        "fixed",
    ///        "sliding"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "zdr": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateGatewayBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub authentication: ::std::option::Option<bool>,
        pub cache_invalidate_on_update: bool,
        pub cache_ttl: ::std::option::Option<u64>,
        pub collect_logs: bool,
        ///gateway id
        pub id: AigConfigCreateGatewayBodyId,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_default: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management_strategy:
            ::std::option::Option<AigConfigCreateGatewayBodyLogManagementStrategy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush_public_key: ::std::option::Option<AigConfigCreateGatewayBodyLogpushPublicKey>,
        pub rate_limiting_interval: ::std::option::Option<u64>,
        pub rate_limiting_limit: ::std::option::Option<u64>,
        pub rate_limiting_technique: AigConfigCreateGatewayBodyRateLimitingTechnique,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zdr: ::std::option::Option<bool>,
    }

    impl AigConfigCreateGatewayBody {
        pub fn builder() -> crate::ai::builder::AigConfigCreateGatewayBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateGatewayBodyId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateGatewayBodyId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateGatewayBodyId> for ::std::string::String {
        fn from(value: AigConfigCreateGatewayBodyId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateGatewayBodyId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigCreateGatewayBodyId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateGatewayBodyId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateGatewayBodyId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateGatewayBodyId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateGatewayBodyLogpushPublicKey`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 16,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateGatewayBodyLogpushPublicKey(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateGatewayBodyLogpushPublicKey> for ::std::string::String {
        fn from(value: AigConfigCreateGatewayBodyLogpushPublicKey) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 16usize {
                return Err("shorter than 16 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateGatewayBodyLogpushPublicKey {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateProvidersBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "alias",
    ///    "default_config",
    ///    "provider_slug",
    ///    "secret",
    ///    "secret_id"
    ///  ],
    ///  "properties": {
    ///    "alias": {
    ///      "type": "string"
    ///    },
    ///    "default_config": {
    ///      "type": "boolean"
    ///    },
    ///    "provider_slug": {
    ///      "type": "string"
    ///    },
    ///    "rate_limit": {
    ///      "type": "number"
    ///    },
    ///    "rate_limit_period": {
    ///      "type": "number"
    ///    },
    ///    "secret": {
    ///      "type": "string"
    ///    },
    ///    "secret_id": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateProvidersBody {
        pub alias: ::std::string::String,
        pub default_config: bool,
        pub provider_slug: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rate_limit: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rate_limit_period: ::std::option::Option<f64>,
        pub secret: ::std::string::String,
        pub secret_id: ::std::string::String,
    }

    impl AigConfigCreateProvidersBody {
        pub fn builder() -> crate::ai::builder::AigConfigCreateProvidersBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigCreateProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateProvidersGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigCreateProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteDatasetGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteEvaluationsGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigDeleteGatewayLogsFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "id",
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "request_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "model_type",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback",
    ///        "event_id",
    ///        "metadata.key",
    ///        "metadata.value",
    ///        "prompts.prompt_id",
    ///        "prompts.version_id",
    ///        "authentication",
    ///        "wholesale",
    ///        "compatibilityMode",
    ///        "dlp_action"
    ///      ]
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "neq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ]
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": [
    ///              "string",
    ///              "null"
    ///            ]
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigDeleteGatewayLogsFiltersItem {
        pub key: AigConfigDeleteGatewayLogsFiltersItemKey,
        pub operator: AigConfigDeleteGatewayLogsFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigDeleteGatewayLogsFiltersItemValueItem>,
    }

    impl AigConfigDeleteGatewayLogsFiltersItem {
        pub fn builder() -> crate::ai::builder::AigConfigDeleteGatewayLogsFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigDeleteGatewayLogsFiltersItemValueItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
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
    pub enum AigConfigDeleteGatewayLogsFiltersItemValueItem {
        Variant0(::std::option::Option<::std::string::String>),
        Variant1(f64),
        Variant2(bool),
    }

    impl ::std::convert::From<f64> for AigConfigDeleteGatewayLogsFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Variant1(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigDeleteGatewayLogsFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Variant2(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteGatewayLogsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteGatewayLogsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteGatewayLogsGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteGatewayLogsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteGatewayLogsGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteGatewayLogsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteGatewayLogsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteGatewayLogsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteGatewayLogsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteProvidersGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigFetchDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigFetchDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigFetchDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigFetchDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigFetchDatasetGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigFetchDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigFetchDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigFetchDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigFetchDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigFetchEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigFetchEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigFetchEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigFetchEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigFetchEvaluationsGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigFetchEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigFetchEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigFetchEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigFetchEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigFetchGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigFetchGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigFetchGatewayId> for ::std::string::String {
        fn from(value: AigConfigFetchGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigFetchGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigFetchGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigFetchGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigFetchGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigFetchGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayLogDetailGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayLogDetailGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayLogDetailGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayLogDetailGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayLogDetailGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayLogDetailGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayLogDetailGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayLogDetailGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayLogDetailGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayLogRequestGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayLogRequestGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayLogRequestGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayLogRequestGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayLogRequestGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayLogRequestGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayLogRequestGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayLogRequestGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayLogRequestGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayLogResponseGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayLogResponseGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayLogResponseGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayLogResponseGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayLogResponseGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayLogResponseGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayLogResponseGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayLogResponseGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayLogResponseGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayUrlGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayUrlGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayUrlGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayUrlGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayUrlGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayUrlGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayUrlGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayUrlGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayUrlGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigListDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListDatasetGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigListDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigListEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListEvaluationsGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigListEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListEvaluationsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigListGatewayLogsFeedback`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "deprecated": true,
    ///  "type": "number",
    ///  "enum": [
    ///    -1.0,
    ///    0.0,
    ///    1.0
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct AigConfigListGatewayLogsFeedback(f64);

    impl ::std::ops::Deref for AigConfigListGatewayLogsFeedback {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListGatewayLogsFeedback> for f64 {
        fn from(value: AigConfigListGatewayLogsFeedback) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<f64> for AigConfigListGatewayLogsFeedback {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: f64) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if ![-1.0_f64, 0.0_f64, 1.0_f64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListGatewayLogsFeedback {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<f64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///`AigConfigListGatewayLogsFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "id",
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "request_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "model_type",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback",
    ///        "event_id",
    ///        "metadata.key",
    ///        "metadata.value",
    ///        "prompts.prompt_id",
    ///        "prompts.version_id",
    ///        "authentication",
    ///        "wholesale",
    ///        "compatibilityMode",
    ///        "dlp_action"
    ///      ]
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "neq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ]
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": [
    ///              "string",
    ///              "null"
    ///            ]
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigListGatewayLogsFiltersItem {
        pub key: AigConfigListGatewayLogsFiltersItemKey,
        pub operator: AigConfigListGatewayLogsFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigListGatewayLogsFiltersItemValueItem>,
    }

    impl AigConfigListGatewayLogsFiltersItem {
        pub fn builder() -> crate::ai::builder::AigConfigListGatewayLogsFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigListGatewayLogsFiltersItemValueItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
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
    pub enum AigConfigListGatewayLogsFiltersItemValueItem {
        Variant0(::std::option::Option<::std::string::String>),
        Variant1(f64),
        Variant2(bool),
    }

    impl ::std::convert::From<f64> for AigConfigListGatewayLogsFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Variant1(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigListGatewayLogsFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Variant2(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListGatewayLogsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListGatewayLogsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListGatewayLogsGatewayId> for ::std::string::String {
        fn from(value: AigConfigListGatewayLogsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListGatewayLogsGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigListGatewayLogsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListGatewayLogsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListGatewayLogsGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListGatewayLogsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigListProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListProvidersGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigListProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigPatchGatewayLogBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "feedback": {
    ///      "type": [
    ///        "number",
    ///        "null"
    ///      ],
    ///      "maximum": 1.0,
    ///      "minimum": -1.0
    ///    },
    ///    "metadata": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "additionalProperties": {
    ///        "anyOf": [
    ///          {
    ///            "type": "string"
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      }
    ///    },
    ///    "score": {
    ///      "type": [
    ///        "number",
    ///        "null"
    ///      ],
    ///      "maximum": 100.0,
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPatchGatewayLogBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub feedback: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub metadata: ::std::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPatchGatewayLogBodyMetadataValue,
            >,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub score: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for AigConfigPatchGatewayLogBody {
        fn default() -> Self {
            Self {
                feedback: Default::default(),
                metadata: Default::default(),
                score: Default::default(),
            }
        }
    }

    impl AigConfigPatchGatewayLogBody {
        pub fn builder() -> crate::ai::builder::AigConfigPatchGatewayLogBody {
            Default::default()
        }
    }

    ///`AigConfigPatchGatewayLogBodyMetadataValue`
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
    pub enum AigConfigPatchGatewayLogBodyMetadataValue {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AigConfigPatchGatewayLogBodyMetadataValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AigConfigPatchGatewayLogBodyMetadataValue {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigPatchGatewayLogBodyMetadataValue {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigPatchGatewayLogGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigPatchGatewayLogGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigPatchGatewayLogGatewayId> for ::std::string::String {
        fn from(value: AigConfigPatchGatewayLogGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigPatchGatewayLogGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigPatchGatewayLogGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigPatchGatewayLogGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigPatchGatewayLogGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigPatchGatewayLogGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elements",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "elements": {
    ///      "type": "array",
    ///      "items": {
    ///        "oneOf": [
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "next"
    ///                ],
    ///                "properties": {
    ///                  "next": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "start"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "false",
    ///                  "true"
    ///                ],
    ///                "properties": {
    ///                  "false": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "true": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "properties": {
    ///                  "conditions": {
    ///                    "type": "object"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "conditional"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "percentage"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "key",
    ///                  "limit",
    ///                  "limitType",
    ///                  "window"
    ///                ],
    ///                "properties": {
    ///                  "key": {
    ///                    "type": "string"
    ///                  },
    ///                  "limit": {
    ///                    "type": "number"
    ///                  },
    ///                  "limitType": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "count",
    ///                      "cost"
    ///                    ]
    ///                  },
    ///                  "window": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "rate"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "model",
    ///                  "provider",
    ///                  "retries",
    ///                  "timeout"
    ///                ],
    ///                "properties": {
    ///                  "model": {
    ///                    "type": "string"
    ///                  },
    ///                  "provider": {
    ///                    "type": "string"
    ///                  },
    ///                  "retries": {
    ///                    "type": "number"
    ///                  },
    ///                  "timeout": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "model"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "end"
    ///                ]
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBody {
        pub elements: ::std::vec::Vec<AigConfigPostGatewayDynamicRouteBodyElementsItem>,
        pub name: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBody {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBody {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "next"
    ///          ],
    ///          "properties": {
    ///            "next": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "start"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "false",
    ///            "true"
    ///          ],
    ///          "properties": {
    ///            "false": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "true": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "properties": {
    ///            "conditions": {
    ///              "type": "object"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "conditional"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "percentage"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "key",
    ///            "limit",
    ///            "limitType",
    ///            "window"
    ///          ],
    ///          "properties": {
    ///            "key": {
    ///              "type": "string"
    ///            },
    ///            "limit": {
    ///              "type": "number"
    ///            },
    ///            "limitType": {
    ///              "type": "string",
    ///              "enum": [
    ///                "count",
    ///                "cost"
    ///              ]
    ///            },
    ///            "window": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "rate"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "model",
    ///            "provider",
    ///            "retries",
    ///            "timeout"
    ///          ],
    ///          "properties": {
    ///            "model": {
    ///              "type": "string"
    ///            },
    ///            "provider": {
    ///              "type": "string"
    ///            },
    ///            "retries": {
    ///              "type": "number"
    ///            },
    ///            "timeout": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "model"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "end"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "type")]
    pub enum AigConfigPostGatewayDynamicRouteBodyElementsItem {
        #[serde(rename = "start")]
        Start {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
        },
        #[serde(rename = "conditional")]
        Conditional {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteBodyElementsItemProperties,
        },
        #[serde(rename = "percentage")]
        Percentage {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue,
            >,
        },
        #[serde(rename = "rate")]
        Rate {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteBodyElementsItemProperties,
        },
        #[serde(rename = "model")]
        Model {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteBodyElementsItemProperties,
        },
        #[serde(rename = "end")]
        End {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue,
            >,
        },
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "next"
    ///  ],
    ///  "properties": {
    ///    "next": {
    ///      "type": "object",
    ///      "required": [
    ///        "elementId"
    ///      ],
    ///      "properties": {
    ///        "elementId": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs {
        pub next: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "conditions": {
    ///      "type": "object"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub conditions: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl ::std::default::Default for AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
        fn default() -> Self {
            Self {
                conditions: Default::default(),
            }
        }
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteDeploymentBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "comment",
    ///    "version_id"
    ///  ],
    ///  "properties": {
    ///    "comment": {
    ///      "examples": [
    ///        "Route Deployment Comment"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "version_id": {
    ///      "examples": [
    ///        "54442216"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteDeploymentBody {
        pub comment: ::std::string::String,
        pub version_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteDeploymentBody {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteDeploymentBody {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "comment",
    ///    "elements"
    ///  ],
    ///  "properties": {
    ///    "comment": {
    ///      "examples": [
    ///        "Route Version Comment"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "elements": {
    ///      "type": "array",
    ///      "items": {
    ///        "oneOf": [
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "next"
    ///                ],
    ///                "properties": {
    ///                  "next": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "start"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "false",
    ///                  "true"
    ///                ],
    ///                "properties": {
    ///                  "false": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "true": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "properties": {
    ///                  "conditions": {
    ///                    "type": "object"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "conditional"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "percentage"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "key",
    ///                  "limit",
    ///                  "limitType",
    ///                  "window"
    ///                ],
    ///                "properties": {
    ///                  "key": {
    ///                    "type": "string"
    ///                  },
    ///                  "limit": {
    ///                    "type": "number"
    ///                  },
    ///                  "limitType": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "count",
    ///                      "cost"
    ///                    ]
    ///                  },
    ///                  "window": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "rate"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "model",
    ///                  "provider",
    ///                  "retries",
    ///                  "timeout"
    ///                ],
    ///                "properties": {
    ///                  "model": {
    ///                    "type": "string"
    ///                  },
    ///                  "provider": {
    ///                    "type": "string"
    ///                  },
    ///                  "retries": {
    ///                    "type": "number"
    ///                  },
    ///                  "timeout": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "model"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "end"
    ///                ]
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBody {
        pub comment: ::std::string::String,
        pub elements: ::std::vec::Vec<AigConfigPostGatewayDynamicRouteVersionBodyElementsItem>,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBody {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBody {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "next"
    ///          ],
    ///          "properties": {
    ///            "next": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "start"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "false",
    ///            "true"
    ///          ],
    ///          "properties": {
    ///            "false": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "true": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "properties": {
    ///            "conditions": {
    ///              "type": "object"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "conditional"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "percentage"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "key",
    ///            "limit",
    ///            "limitType",
    ///            "window"
    ///          ],
    ///          "properties": {
    ///            "key": {
    ///              "type": "string"
    ///            },
    ///            "limit": {
    ///              "type": "number"
    ///            },
    ///            "limitType": {
    ///              "type": "string",
    ///              "enum": [
    ///                "count",
    ///                "cost"
    ///              ]
    ///            },
    ///            "window": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "rate"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "model",
    ///            "provider",
    ///            "retries",
    ///            "timeout"
    ///          ],
    ///          "properties": {
    ///            "model": {
    ///              "type": "string"
    ///            },
    ///            "provider": {
    ///              "type": "string"
    ///            },
    ///            "retries": {
    ///              "type": "number"
    ///            },
    ///            "timeout": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "model"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "end"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "type")]
    pub enum AigConfigPostGatewayDynamicRouteVersionBodyElementsItem {
        #[serde(rename = "start")]
        Start {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
        },
        #[serde(rename = "conditional")]
        Conditional {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties,
        },
        #[serde(rename = "percentage")]
        Percentage {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue,
            >,
        },
        #[serde(rename = "rate")]
        Rate {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties,
        },
        #[serde(rename = "model")]
        Model {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties,
        },
        #[serde(rename = "end")]
        End {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue,
            >,
        },
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "next"
    ///  ],
    ///  "properties": {
    ///    "next": {
    ///      "type": "object",
    ///      "required": [
    ///        "elementId"
    ///      ],
    ///      "properties": {
    ///        "elementId": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs {
        pub next: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs {
        pub fn builder() -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback {
        pub fn builder(
        ) -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse {
        pub fn builder(
        ) -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext {
        pub fn builder(
        ) -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess {
        pub fn builder(
        ) -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue {
        pub fn builder(
        ) -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue {
        pub fn builder(
        ) -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "conditions": {
    ///      "type": "object"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub conditions: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl ::std::default::Default for AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
        fn default() -> Self {
            Self {
                conditions: Default::default(),
            }
        }
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
        pub fn builder(
        ) -> crate::ai::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
            Default::default()
        }
    }

    ///`AigConfigUpdateDatasetBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enable",
    ///    "filters",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "enable": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "filters": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "key",
    ///          "operator",
    ///          "value"
    ///        ],
    ///        "properties": {
    ///          "key": {
    ///            "type": "string",
    ///            "enum": [
    ///              "created_at",
    ///              "request_content_type",
    ///              "response_content_type",
    ///              "success",
    ///              "cached",
    ///              "provider",
    ///              "model",
    ///              "cost",
    ///              "tokens",
    ///              "tokens_in",
    ///              "tokens_out",
    ///              "duration",
    ///              "feedback"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "operator": {
    ///            "type": "string",
    ///            "enum": [
    ///              "eq",
    ///              "contains",
    ///              "lt",
    ///              "gt"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "value": {
    ///            "type": "array",
    ///            "items": {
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
    ///            },
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      }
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
    pub struct AigConfigUpdateDatasetBody {
        pub enable: bool,
        pub filters: ::std::vec::Vec<AigConfigUpdateDatasetBodyFiltersItem>,
        pub name: ::std::string::String,
    }

    impl AigConfigUpdateDatasetBody {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateDatasetBody {
            Default::default()
        }
    }

    ///`AigConfigUpdateDatasetBodyFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": "string"
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      },
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateDatasetBodyFiltersItem {
        pub key: AigConfigUpdateDatasetBodyFiltersItemKey,
        pub operator: AigConfigUpdateDatasetBodyFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigUpdateDatasetBodyFiltersItemValueItem>,
    }

    impl AigConfigUpdateDatasetBodyFiltersItem {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateDatasetBodyFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateDatasetBodyFiltersItemValueItem`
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
    pub enum AigConfigUpdateDatasetBodyFiltersItemValueItem {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AigConfigUpdateDatasetBodyFiltersItemValueItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AigConfigUpdateDatasetBodyFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigUpdateDatasetBodyFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigUpdateDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateDatasetGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigUpdateDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateDatasetGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigUpdateGatewayBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "cache_invalidate_on_update",
    ///    "cache_ttl",
    ///    "collect_logs",
    ///    "rate_limiting_interval",
    ///    "rate_limiting_limit",
    ///    "rate_limiting_technique"
    ///  ],
    ///  "properties": {
    ///    "authentication": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_invalidate_on_update": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_ttl": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "collect_logs": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "dlp": {
    ///      "anyOf": [
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "action",
    ///            "enabled",
    ///            "profiles"
    ///          ],
    ///          "properties": {
    ///            "action": {
    ///              "type": "string",
    ///              "enum": [
    ///                "BLOCK",
    ///                "FLAG"
    ///              ]
    ///            },
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "profiles": {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "enabled",
    ///            "policies"
    ///          ],
    ///          "properties": {
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "policies": {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object",
    ///                "required": [
    ///                  "action",
    ///                  "check",
    ///                  "enabled",
    ///                  "id",
    ///                  "profiles"
    ///                ],
    ///                "properties": {
    ///                  "action": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "FLAG",
    ///                      "BLOCK"
    ///                    ]
    ///                  },
    ///                  "check": {
    ///                    "type": "array",
    ///                    "items": {
    ///                      "type": "string",
    ///                      "enum": [
    ///                        "REQUEST",
    ///                        "RESPONSE"
    ///                      ]
    ///                    }
    ///                  },
    ///                  "enabled": {
    ///                    "type": "boolean"
    ///                  },
    ///                  "id": {
    ///                    "type": "string"
    ///                  },
    ///                  "profiles": {
    ///                    "type": "array",
    ///                    "items": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              }
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    "is_default": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "log_management": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "maximum": 10000000.0,
    ///      "minimum": 10000.0,
    ///      "x-auditable": true
    ///    },
    ///    "log_management_strategy": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        "STOP_INSERTING",
    ///        "DELETE_OLDEST"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "logpush": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "logpush_public_key": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "minLength": 16,
    ///      "x-auditable": true
    ///    },
    ///    "otel": {
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "authorization",
    ///          "headers",
    ///          "url"
    ///        ],
    ///        "properties": {
    ///          "authorization": {
    ///            "type": "string"
    ///          },
    ///          "headers": {
    ///            "type": "object",
    ///            "additionalProperties": {
    ///              "type": "string"
    ///            }
    ///          },
    ///          "url": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_interval": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_limit": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_technique": {
    ///      "type": "string",
    ///      "enum": [
    ///        "fixed",
    ///        "sliding"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "store_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "stripe": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "required": [
    ///        "authorization",
    ///        "usage_events"
    ///      ],
    ///      "properties": {
    ///        "authorization": {
    ///          "type": "string"
    ///        },
    ///        "usage_events": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "payload"
    ///            ],
    ///            "properties": {
    ///              "payload": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "zdr": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub authentication: ::std::option::Option<bool>,
        pub cache_invalidate_on_update: bool,
        pub cache_ttl: ::std::option::Option<u64>,
        pub collect_logs: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dlp: ::std::option::Option<AigConfigUpdateGatewayBodyDlp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_default: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management_strategy:
            ::std::option::Option<AigConfigUpdateGatewayBodyLogManagementStrategy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush_public_key: ::std::option::Option<AigConfigUpdateGatewayBodyLogpushPublicKey>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub otel: ::std::option::Option<::std::vec::Vec<AigConfigUpdateGatewayBodyOtelItem>>,
        pub rate_limiting_interval: ::std::option::Option<u64>,
        pub rate_limiting_limit: ::std::option::Option<u64>,
        pub rate_limiting_technique: AigConfigUpdateGatewayBodyRateLimitingTechnique,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub store_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stripe: ::std::option::Option<AigConfigUpdateGatewayBodyStripe>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zdr: ::std::option::Option<bool>,
    }

    impl AigConfigUpdateGatewayBody {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateGatewayBody {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyDlp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "action",
    ///        "enabled",
    ///        "profiles"
    ///      ],
    ///      "properties": {
    ///        "action": {
    ///          "type": "string",
    ///          "enum": [
    ///            "BLOCK",
    ///            "FLAG"
    ///          ]
    ///        },
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "profiles": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "enabled",
    ///        "policies"
    ///      ],
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "policies": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "action",
    ///              "check",
    ///              "enabled",
    ///              "id",
    ///              "profiles"
    ///            ],
    ///            "properties": {
    ///              "action": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "FLAG",
    ///                  "BLOCK"
    ///                ]
    ///              },
    ///              "check": {
    ///                "type": "array",
    ///                "items": {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "REQUEST",
    ///                    "RESPONSE"
    ///                  ]
    ///                }
    ///              },
    ///              "enabled": {
    ///                "type": "boolean"
    ///              },
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "profiles": {
    ///                "type": "array",
    ///                "items": {
    ///                  "type": "string"
    ///                }
    ///              }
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
    #[serde(untagged)]
    pub enum AigConfigUpdateGatewayBodyDlp {
        Variant0 {
            action: AigConfigUpdateGatewayBodyDlpVariant0Action,
            enabled: bool,
            profiles: ::std::vec::Vec<::std::string::String>,
        },
        Variant1 {
            enabled: bool,
            policies: ::std::vec::Vec<AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem>,
        },
    }

    ///`AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action",
    ///    "check",
    ///    "enabled",
    ///    "id",
    ///    "profiles"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "type": "string",
    ///      "enum": [
    ///        "FLAG",
    ///        "BLOCK"
    ///      ]
    ///    },
    ///    "check": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "enum": [
    ///          "REQUEST",
    ///          "RESPONSE"
    ///        ]
    ///      }
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string"
    ///    },
    ///    "profiles": {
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
    pub struct AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem {
        pub action: AigConfigUpdateGatewayBodyDlpVariant1PoliciesItemAction,
        pub check: ::std::vec::Vec<AigConfigUpdateGatewayBodyDlpVariant1PoliciesItemCheckItem>,
        pub enabled: bool,
        pub id: ::std::string::String,
        pub profiles: ::std::vec::Vec<::std::string::String>,
    }

    impl AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyLogpushPublicKey`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 16,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateGatewayBodyLogpushPublicKey(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateGatewayBodyLogpushPublicKey> for ::std::string::String {
        fn from(value: AigConfigUpdateGatewayBodyLogpushPublicKey) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 16usize {
                return Err("shorter than 16 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateGatewayBodyLogpushPublicKey {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigUpdateGatewayBodyOtelItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "authorization",
    ///    "headers",
    ///    "url"
    ///  ],
    ///  "properties": {
    ///    "authorization": {
    ///      "type": "string"
    ///    },
    ///    "headers": {
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "url": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBodyOtelItem {
        pub authorization: ::std::string::String,
        pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        pub url: ::std::string::String,
    }

    impl AigConfigUpdateGatewayBodyOtelItem {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateGatewayBodyOtelItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyStripe`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "authorization",
    ///    "usage_events"
    ///  ],
    ///  "properties": {
    ///    "authorization": {
    ///      "type": "string"
    ///    },
    ///    "usage_events": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "payload"
    ///        ],
    ///        "properties": {
    ///          "payload": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBodyStripe {
        pub authorization: ::std::string::String,
        pub usage_events: ::std::vec::Vec<AigConfigUpdateGatewayBodyStripeUsageEventsItem>,
    }

    impl AigConfigUpdateGatewayBodyStripe {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateGatewayBodyStripe {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyStripeUsageEventsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "payload"
    ///  ],
    ///  "properties": {
    ///    "payload": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBodyStripeUsageEventsItem {
        pub payload: ::std::string::String,
    }

    impl AigConfigUpdateGatewayBodyStripeUsageEventsItem {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateGatewayBodyStripeUsageEventsItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayDynamicRouteBody`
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
    ///      "examples": [
    ///        "Route Name"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayDynamicRouteBody {
        pub name: ::std::string::String,
    }

    impl AigConfigUpdateGatewayDynamicRouteBody {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateGatewayDynamicRouteBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateGatewayId> for ::std::string::String {
        fn from(value: AigConfigUpdateGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigUpdateGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigUpdateProvidersBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "secret"
    ///  ],
    ///  "properties": {
    ///    "secret": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateProvidersBody {
        pub secret: ::std::string::String,
    }

    impl AigConfigUpdateProvidersBody {
        pub fn builder() -> crate::ai::builder::AigConfigUpdateProvidersBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigUpdateProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateProvidersGatewayId {
        type Err = crate::ai::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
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

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigUpdateProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateProvidersGatewayId {
        type Error = crate::ai::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::ai::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::ai::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
