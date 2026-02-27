use crate::cloudflare::types::*;

    ///`CloudflarePipelinesConnectionSchema`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "fields": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/cloudflare-pipelines_SourceField"
    ///      }
    ///    },
    ///    "format": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudflare-pipelines_Format"
    ///        }
    ///      ]
    ///    },
    ///    "inferred": {
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesConnectionSchema {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub fields: ::std::vec::Vec<CloudflarePipelinesSourceField>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub format: ::std::option::Option<CloudflarePipelinesFormat>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub inferred: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for CloudflarePipelinesConnectionSchema {
        fn default() -> Self {
            Self {
                fields: Default::default(),
                format: Default::default(),
                inferred: Default::default(),
            }
        }
    }

    impl CloudflarePipelinesConnectionSchema {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesConnectionSchema {
            Default::default()
        }
    }

    ///`CloudflarePipelinesFieldType`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "title": "Int32",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "int32"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "Int64",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "int64"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "Float32",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "float32"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "Float64",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "float64"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "Bool",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "bool"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "String",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "string"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "Binary",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "binary"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "Timestamp",
    ///      "allOf": [
    ///        {
    ///          "$ref":
    /// "#/components/schemas/cloudflare-pipelines_TimestampField"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "timestamp"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Json",
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "json"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "Struct",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudflare-pipelines_StructField"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "struct"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "List",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudflare-pipelines_ListField"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "list"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum CloudflarePipelinesFieldType {
        Int32 {
            #[serde(rename = "type")]
            type_: Int32Type,
        },
        Int64 {
            #[serde(rename = "type")]
            type_: Int64Type,
        },
        Float32 {
            #[serde(rename = "type")]
            type_: Float32Type,
        },
        Float64 {
            #[serde(rename = "type")]
            type_: Float64Type,
        },
        Bool {
            #[serde(rename = "type")]
            type_: BoolType,
        },
        String {
            #[serde(rename = "type")]
            type_: StringType,
        },
        Binary {
            #[serde(rename = "type")]
            type_: BinaryType,
        },
        Timestamp {
            #[serde(rename = "type")]
            type_: TimestampType,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            unit: ::std::option::Option<CloudflarePipelinesTimestampUnit>,
        },
        Json {
            #[serde(rename = "type")]
            type_: JsonType,
        },
        Struct {
            fields: ::std::vec::Vec<CloudflarePipelinesSourceField>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: StructType,
        },
        List {
            items: CloudflarePipelinesSourceField,
            #[serde(rename = "type")]
            type_: ListType,
        },
    }

    ///`CloudflarePipelinesFormat`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "title": "Json",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/cloudflare-pipelines_JsonFormat"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "json"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Parquet",
    ///      "allOf": [
    ///        {
    ///          "$ref":
    /// "#/components/schemas/cloudflare-pipelines_ParquetFormat"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "parquet"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum CloudflarePipelinesFormat {
        Json {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            decimal_encoding: ::std::option::Option<CloudflarePipelinesDecimalEncoding>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            timestamp_format: ::std::option::Option<CloudflarePipelinesTimestampFormat>,
            #[serde(rename = "type")]
            type_: JsonType,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            unstructured: ::std::option::Option<bool>,
        },
        Parquet {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            compression: ::std::option::Option<CloudflarePipelinesParquetCompression>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            row_group_bytes: ::std::option::Option<i64>,
            #[serde(rename = "type")]
            type_: ParquetType,
        },
    }

    ///`CloudflarePipelinesJsonFormat`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "decimal_encoding": {
    ///      "$ref": "#/components/schemas/cloudflare-pipelines_DecimalEncoding"
    ///    },
    ///    "timestamp_format": {
    ///      "$ref": "#/components/schemas/cloudflare-pipelines_TimestampFormat"
    ///    },
    ///    "unstructured": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesJsonFormat {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub decimal_encoding: ::std::option::Option<CloudflarePipelinesDecimalEncoding>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub timestamp_format: ::std::option::Option<CloudflarePipelinesTimestampFormat>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub unstructured: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for CloudflarePipelinesJsonFormat {
        fn default() -> Self {
            Self {
                decimal_encoding: Default::default(),
                timestamp_format: Default::default(),
                unstructured: Default::default(),
            }
        }
    }

    impl CloudflarePipelinesJsonFormat {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesJsonFormat {
            Default::default()
        }
    }

    ///`CloudflarePipelinesListField`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "items"
    ///  ],
    ///  "properties": {
    ///    "items": {
    ///      "$ref": "#/components/schemas/cloudflare-pipelines_SourceField"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesListField {
        pub items: CloudflarePipelinesSourceField,
    }

    impl CloudflarePipelinesListField {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesListField {
            Default::default()
        }
    }

    ///`CloudflarePipelinesParquetFormat`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "compression": {
    ///      "$ref":
    /// "#/components/schemas/cloudflare-pipelines_ParquetCompression"
    ///    },
    ///    "row_group_bytes": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "format": "int64",
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesParquetFormat {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub compression: ::std::option::Option<CloudflarePipelinesParquetCompression>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub row_group_bytes: ::std::option::Option<i64>,
    }

    impl ::std::default::Default for CloudflarePipelinesParquetFormat {
        fn default() -> Self {
            Self {
                compression: Default::default(),
                row_group_bytes: Default::default(),
            }
        }
    }

    impl CloudflarePipelinesParquetFormat {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesParquetFormat {
            Default::default()
        }
    }

    ///`CloudflarePipelinesPipelineEdge`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dest_id",
    ///    "edge_type",
    ///    "key_type",
    ///    "src_id",
    ///    "value_type"
    ///  ],
    ///  "properties": {
    ///    "dest_id": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "edge_type": {
    ///      "type": "string"
    ///    },
    ///    "key_type": {
    ///      "type": "string"
    ///    },
    ///    "src_id": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "value_type": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesPipelineEdge {
        pub dest_id: i32,
        pub edge_type: ::std::string::String,
        pub key_type: ::std::string::String,
        pub src_id: i32,
        pub value_type: ::std::string::String,
    }

    impl CloudflarePipelinesPipelineEdge {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesPipelineEdge {
            Default::default()
        }
    }

    ///`CloudflarePipelinesPipelineGraph`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "edges",
    ///    "nodes"
    ///  ],
    ///  "properties": {
    ///    "edges": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/cloudflare-pipelines_PipelineEdge"
    ///      }
    ///    },
    ///    "nodes": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/cloudflare-pipelines_PipelineNode"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesPipelineGraph {
        pub edges: ::std::vec::Vec<CloudflarePipelinesPipelineEdge>,
        pub nodes: ::std::vec::Vec<CloudflarePipelinesPipelineNode>,
    }

    impl CloudflarePipelinesPipelineGraph {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesPipelineGraph {
            Default::default()
        }
    }

    ///`CloudflarePipelinesPipelineNode`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "node_id",
    ///    "operator",
    ///    "parallelism"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "node_id": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "operator": {
    ///      "type": "string"
    ///    },
    ///    "parallelism": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesPipelineNode {
        pub description: ::std::string::String,
        pub node_id: i32,
        pub operator: ::std::string::String,
        pub parallelism: i32,
    }

    impl CloudflarePipelinesPipelineNode {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesPipelineNode {
            Default::default()
        }
    }

    ///R2 Data Catalog Sink
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "R2DataCatalogSinkTable",
    ///  "description": "R2 Data Catalog Sink",
    ///  "type": "object",
    ///  "required": [
    ///    "account_id",
    ///    "bucket",
    ///    "table_name",
    ///    "token"
    ///  ],
    ///  "properties": {
    ///    "account_id": {
    ///      "description": "Cloudflare Account ID",
    ///      "examples": [
    ///        "6791973bbe876d621f9e557f891e90b3"
    ///      ],
    ///      "type": "string",
    ///      "format": "uri"
    ///    },
    ///    "bucket": {
    ///      "description": "The R2 Bucket that hosts this catalog",
    ///      "examples": [
    ///        "my-bucket"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "namespace": {
    ///      "title": "Namespace",
    ///      "description": "Table namespace",
    ///      "type": "string"
    ///    },
    ///    "rolling_policy": {
    ///      "title": "File Rolling Policy",
    ///      "description": "Rolling policy for file sinks (when & why to close
    /// a file and open a new one).",
    ///      "type": "object",
    ///      "properties": {
    ///        "file_size_bytes": {
    ///          "title": "File Size",
    ///          "description": "Files will be rolled after reaching this number
    /// of bytes",
    ///          "type": "integer",
    ///          "format": "uint64",
    ///          "minimum": 0.0
    ///        },
    ///        "inactivity_seconds": {
    ///          "title": "Inactivity Seconds",
    ///          "description": "Number of seconds of inactivity to wait before
    /// rolling over to a new file",
    ///          "type": "integer",
    ///          "format": "uint64",
    ///          "minimum": 1.0
    ///        },
    ///        "interval_seconds": {
    ///          "title": "Interval Seconds",
    ///          "description": "Number of seconds to wait before rolling over
    /// to a new file",
    ///          "type": "integer",
    ///          "format": "uint64",
    ///          "minimum": 1.0
    ///        }
    ///      },
    ///      "additionalProperties": false
    ///    },
    ///    "table_name": {
    ///      "title": "Table Name",
    ///      "description": "Table name",
    ///      "type": "string"
    ///    },
    ///    "token": {
    ///      "description": "Authentication token",
    ///      "examples": [
    ///        "\"asdfkj2h34kjhkj\""
    ///      ],
    ///      "type": "string",
    ///      "format": "var-str"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct CloudflarePipelinesR2DataCatalogTable {
        ///Cloudflare Account ID
        pub account_id: ::std::string::String,
        ///The R2 Bucket that hosts this catalog
        pub bucket: ::std::string::String,
        ///Table namespace
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub namespace: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rolling_policy: ::std::option::Option<FileRollingPolicy>,
        ///Table name
        pub table_name: ::std::string::String,
        ///Authentication token
        pub token: ::std::string::String,
    }

    impl CloudflarePipelinesR2DataCatalogTable {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesR2DataCatalogTable {
            Default::default()
        }
    }

    ///`CloudflarePipelinesR2Table`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "R2 Sink",
    ///  "type": "object",
    ///  "required": [
    ///    "account_id",
    ///    "bucket",
    ///    "credentials"
    ///  ],
    ///  "properties": {
    ///    "account_id": {
    ///      "title": "Account ID",
    ///      "description": "Cloudflare Account ID for the bucket",
    ///      "type": "string"
    ///    },
    ///    "bucket": {
    ///      "title": "Bucket",
    ///      "description": "R2 Bucket to write to",
    ///      "type": "string"
    ///    },
    ///    "credentials": {
    ///      "title": "R2 Credentials",
    ///      "type": "object",
    ///      "required": [
    ///        "access_key_id",
    ///        "secret_access_key"
    ///      ],
    ///      "properties": {
    ///        "access_key_id": {
    ///          "title": "Access Key ID",
    ///          "description": "Cloudflare Account ID for the bucket",
    ///          "type": "string",
    ///          "format": "var-str"
    ///        },
    ///        "secret_access_key": {
    ///          "title": "Access Key ID",
    ///          "description": "Cloudflare Account ID for the bucket",
    ///          "type": "string",
    ///          "format": "var-str"
    ///        }
    ///      },
    ///      "additionalProperties": false
    ///    },
    ///    "file_naming": {
    ///      "title": "File Naming",
    ///      "description": "Controls filename prefix/suffix and strategy.",
    ///      "type": "object",
    ///      "properties": {
    ///        "prefix": {
    ///          "title": "Filename Prefix",
    ///          "description": "The prefix to use in file name. i.e
    /// prefix-<uuid>.parquet",
    ///          "type": "string"
    ///        },
    ///        "strategy": {
    ///          "title": "Filename Strategy",
    ///          "description": "Filename generation strategy.",
    ///          "type": "string",
    ///          "enum": [
    ///            "serial",
    ///            "uuid",
    ///            "uuid_v7",
    ///            "ulid"
    ///          ]
    ///        },
    ///        "suffix": {
    ///          "title": "Filename Suffix",
    ///          "description": "This will overwrite the default file suffix.
    /// i.e .parquet, use with caution",
    ///          "type": "string"
    ///        }
    ///      },
    ///      "additionalProperties": false
    ///    },
    ///    "jurisdiction": {
    ///      "title": "Jurisdiction",
    ///      "description": "Jurisdiction this bucket is hosted in",
    ///      "type": "string"
    ///    },
    ///    "partitioning": {
    ///      "title": "Partitioning Configuration",
    ///      "description": "Data-layout partitioning for sinks.",
    ///      "type": "object",
    ///      "properties": {
    ///        "time_pattern": {
    ///          "title": "Time Partition Pattern",
    ///          "description": "The pattern of the date string",
    ///          "examples": [
    ///            "year=%Y/month=%m/day=%d/hour=%H"
    ///          ],
    ///          "type": "string"
    ///        }
    ///      },
    ///      "additionalProperties": false
    ///    },
    ///    "path": {
    ///      "title": "Path",
    ///      "description": "Subpath within the bucket to write to",
    ///      "type": "string"
    ///    },
    ///    "rolling_policy": {
    ///      "title": "File Rolling Policy",
    ///      "description": "Rolling policy for file sinks (when & why to close
    /// a file and open a new one).",
    ///      "type": "object",
    ///      "properties": {
    ///        "file_size_bytes": {
    ///          "title": "File Size",
    ///          "description": "Files will be rolled after reaching this number
    /// of bytes",
    ///          "type": "integer",
    ///          "format": "uint64",
    ///          "minimum": 0.0
    ///        },
    ///        "inactivity_seconds": {
    ///          "title": "Inactivity Seconds",
    ///          "description": "Number of seconds of inactivity to wait before
    /// rolling over to a new file",
    ///          "type": "integer",
    ///          "format": "uint64",
    ///          "minimum": 1.0
    ///        },
    ///        "interval_seconds": {
    ///          "title": "Interval Seconds",
    ///          "description": "Number of seconds to wait before rolling over
    /// to a new file",
    ///          "type": "integer",
    ///          "format": "uint64",
    ///          "minimum": 1.0
    ///        }
    ///      },
    ///      "additionalProperties": false
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct CloudflarePipelinesR2Table {
        ///Cloudflare Account ID for the bucket
        pub account_id: ::std::string::String,
        ///R2 Bucket to write to
        pub bucket: ::std::string::String,
        pub credentials: R2Credentials,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub file_naming: ::std::option::Option<FileNaming>,
        ///Jurisdiction this bucket is hosted in
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub jurisdiction: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub partitioning: ::std::option::Option<PartitioningConfiguration>,
        ///Subpath within the bucket to write to
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub path: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rolling_policy: ::std::option::Option<FileRollingPolicy>,
    }

    impl CloudflarePipelinesR2Table {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesR2Table {
            Default::default()
        }
    }

    ///`CloudflarePipelinesSourceField`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/cloudflare-pipelines_FieldType"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "name"
    ///      ],
    ///      "properties": {
    ///        "metadata_key": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "name": {
    ///          "type": "string"
    ///        },
    ///        "required": {
    ///          "type": "boolean"
    ///        },
    ///        "sql_name": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum CloudflarePipelinesSourceField {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant0Type,
        },
        Variant1 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant1Type,
        },
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant2Type,
        },
        Variant3 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant3Type,
        },
        Variant4 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant4Type,
        },
        Variant5 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant5Type,
        },
        Variant6 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant6Type,
        },
        Variant7 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant7Type,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            unit: ::std::option::Option<CloudflarePipelinesTimestampUnit>,
        },
        Variant8 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant8Type,
        },
        Variant9 {
            fields: ::std::vec::Vec<CloudflarePipelinesSourceField>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant9Type,
        },
        Variant10 {
            items: ::std::boxed::Box<CloudflarePipelinesSourceField>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            metadata_key: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            required: ::std::option::Option<bool>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            sql_name: ::std::option::Option<::std::string::String>,
            #[serde(rename = "type")]
            type_: CloudflarePipelinesSourceFieldVariant10Type,
        },
    }

    ///`CloudflarePipelinesStructField`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "fields"
    ///  ],
    ///  "properties": {
    ///    "fields": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/cloudflare-pipelines_SourceField"
    ///      }
    ///    },
    ///    "name": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesStructField {
        pub fields: ::std::vec::Vec<CloudflarePipelinesSourceField>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
    }

    impl CloudflarePipelinesStructField {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesStructField {
            Default::default()
        }
    }

    ///`CloudflarePipelinesTimestampField`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "unit": {
    ///      "$ref": "#/components/schemas/cloudflare-pipelines_TimestampUnit"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesTimestampField {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub unit: ::std::option::Option<CloudflarePipelinesTimestampUnit>,
    }

    impl ::std::default::Default for CloudflarePipelinesTimestampField {
        fn default() -> Self {
            Self {
                unit: Default::default(),
            }
        }
    }

    impl CloudflarePipelinesTimestampField {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesTimestampField {
            Default::default()
        }
    }

    ///Indicates whether the API call was successful.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicates whether the API call was successful.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CloudflarePipelinesWorkerPipelinesCommonSuccess(pub bool);

    impl ::std::ops::Deref for CloudflarePipelinesWorkerPipelinesCommonSuccess {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<CloudflarePipelinesWorkerPipelinesCommonSuccess> for bool {
        fn from(value: CloudflarePipelinesWorkerPipelinesCommonSuccess) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for CloudflarePipelinesWorkerPipelinesCommonSuccess {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CloudflarePipelinesWorkerPipelinesCommonSuccess {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudflarePipelinesWorkerPipelinesCommonSuccess {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CloudflarePipelinesWorkerPipelinesCommonSuccess {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CloudflarePipelinesWorkerPipelinesCommonSuccess {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///[DEPRECATED] Worker binding source configuration. Use the new streams
    /// API instead.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "[DEPRECATED] Worker binding source configuration. Use
    /// the new streams API instead.",
    ///  "deprecated": true,
    ///  "type": "object",
    ///  "required": [
    ///    "format",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "format": {
    ///      "description": "Specifies the format of source data.",
    ///      "type": "string",
    ///      "enum": [
    ///        "json"
    ///      ]
    ///    },
    ///    "type": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesWorkersPipelinesBindingSource {
        ///Specifies the format of source data.
        pub format: CloudflarePipelinesWorkersPipelinesBindingSourceFormat,
        #[serde(rename = "type")]
        pub type_: ::std::string::String,
    }

    impl CloudflarePipelinesWorkersPipelinesBindingSource {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesBindingSource {
            Default::default()
        }
    }

    ///[DEPRECATED] HTTP source configuration. Use the new streams API instead.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "[DEPRECATED] HTTP source configuration. Use the new
    /// streams API instead.",
    ///  "deprecated": true,
    ///  "type": "object",
    ///  "required": [
    ///    "format",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "authentication": {
    ///      "description": "Specifies whether authentication is required to
    /// send to this pipeline via HTTP.",
    ///      "type": "boolean"
    ///    },
    ///    "cors": {
    ///      "type": "object",
    ///      "properties": {
    ///        "origins": {
    ///          "description": "Specifies allowed origins to allow Cross Origin
    /// HTTP Requests.",
    ///          "examples": [
    ///            [
    ///              "*"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          },
    ///          "maxItems": 5
    ///        }
    ///      }
    ///    },
    ///    "format": {
    ///      "description": "Specifies the format of source data.",
    ///      "type": "string",
    ///      "enum": [
    ///        "json"
    ///      ]
    ///    },
    ///    "type": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesWorkersPipelinesHttpSource {
        ///Specifies whether authentication is required to send to this
        /// pipeline via HTTP.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub authentication: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cors: ::std::option::Option<CloudflarePipelinesWorkersPipelinesHttpSourceCors>,
        ///Specifies the format of source data.
        pub format: CloudflarePipelinesWorkersPipelinesHttpSourceFormat,
        #[serde(rename = "type")]
        pub type_: ::std::string::String,
    }

    impl CloudflarePipelinesWorkersPipelinesHttpSource {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesHttpSource {
            Default::default()
        }
    }

    ///`CloudflarePipelinesWorkersPipelinesHttpSourceCors`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "origins": {
    ///      "description": "Specifies allowed origins to allow Cross Origin
    /// HTTP Requests.",
    ///      "examples": [
    ///        [
    ///          "*"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "maxItems": 5
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesWorkersPipelinesHttpSourceCors {
        ///Specifies allowed origins to allow Cross Origin HTTP Requests.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub origins: ::std::vec::Vec<::std::string::String>,
    }

    impl ::std::default::Default for CloudflarePipelinesWorkersPipelinesHttpSourceCors {
        fn default() -> Self {
            Self {
                origins: Default::default(),
            }
        }
    }

    impl CloudflarePipelinesWorkersPipelinesHttpSourceCors {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesHttpSourceCors {
            Default::default()
        }
    }

    ///[DEPRECATED] Describes the configuration of a pipeline. Use the new
    /// streams/sinks/pipelines API instead.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "[DEPRECATED] Describes the configuration of a pipeline.
    /// Use the new streams/sinks/pipelines API instead.",
    ///  "deprecated": true,
    ///  "type": "object",
    ///  "required": [
    ///    "destination",
    ///    "endpoint",
    ///    "id",
    ///    "name",
    ///    "source",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "destination": {
    ///      "type": "object",
    ///      "required": [
    ///        "batch",
    ///        "compression",
    ///        "format",
    ///        "path",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "batch": {
    ///          "type": "object",
    ///          "required": [
    ///            "max_bytes",
    ///            "max_duration_s",
    ///            "max_rows"
    ///          ],
    ///          "properties": {
    ///            "max_bytes": {
    ///              "description": "Specifies rough maximum size of files.",
    ///              "type": "integer",
    ///              "maximum": 100000000.0,
    ///              "minimum": 1000.0
    ///            },
    ///            "max_duration_s": {
    ///              "description": "Specifies duration to wait to aggregate
    /// batches files.",
    ///              "type": "number",
    ///              "maximum": 300.0,
    ///              "minimum": 0.25
    ///            },
    ///            "max_rows": {
    ///              "description": "Specifies rough maximum number of rows per
    /// file.",
    ///              "type": "integer",
    ///              "maximum": 10000000.0,
    ///              "minimum": 100.0
    ///            }
    ///          }
    ///        },
    ///        "compression": {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "description": "Specifies the desired compression algorithm
    /// and format.",
    ///              "examples": [
    ///                "gzip"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "none",
    ///                "gzip",
    ///                "deflate"
    ///              ]
    ///            }
    ///          }
    ///        },
    ///        "format": {
    ///          "description": "Specifies the format of data to deliver.",
    ///          "type": "string",
    ///          "enum": [
    ///            "json"
    ///          ]
    ///        },
    ///        "path": {
    ///          "examples": [
    ///            {
    ///              "bucket": "bucket",
    ///              "prefix": "base"
    ///            }
    ///          ],
    ///          "type": "object",
    ///          "required": [
    ///            "bucket"
    ///          ],
    ///          "properties": {
    ///            "bucket": {
    ///              "description": "Specifies the R2 Bucket to store files.",
    ///              "examples": [
    ///                "bucket"
    ///              ],
    ///              "type": "string"
    ///            },
    ///            "filename": {
    ///              "description": "Specifies the name pattern to for
    /// individual data files.",
    ///              "examples": [
    ///                "${slug}${extension}"
    ///              ],
    ///              "allOf": [
    ///                {
    ///                  "type": "string"
    ///                },
    ///                {
    ///                  "type": "string"
    ///                }
    ///              ]
    ///            },
    ///            "filepath": {
    ///              "description": "Specifies the name pattern for directory.",
    ///              "examples": [
    ///                "${date}/${hour}"
    ///              ],
    ///              "type": "string"
    ///            },
    ///            "prefix": {
    ///              "description": "Specifies the base directory within the
    /// bucket.",
    ///              "examples": [
    ///                "base"
    ///              ],
    ///              "type": "string"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "Specifies the type of destination.",
    ///          "type": "string",
    ///          "enum": [
    ///            "r2"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    "endpoint": {
    ///      "description": "Indicates the endpoint URL to send traffic.",
    ///      "examples": [
    ///        "https://123f8a8258064ed892a347f173372359.pipelines.cloudflare.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "description": "Specifies the pipeline identifier.",
    ///      "examples": [
    ///        "123f8a8258064ed892a347f173372359"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "description": "Defines the name of the pipeline.",
    ///      "examples": [
    ///        "sample_pipeline"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 128,
    ///      "minLength": 1
    ///    },
    ///    "source": {
    ///      "type": "array",
    ///      "items": {
    ///        "oneOf": [
    ///          {
    ///            "$ref":
    /// "#/components/schemas/
    /// cloudflare-pipelines_workers_pipelines_http_source"
    ///          },
    ///          {
    ///            "$ref":
    /// "#/components/schemas/
    /// cloudflare-pipelines_workers_pipelines_binding_source"
    ///          }
    ///        ]
    ///      },
    ///      "minItems": 1
    ///    },
    ///    "version": {
    ///      "description": "Indicates the version number of last saved
    /// configuration.",
    ///      "examples": [
    ///        2
    ///      ],
    ///      "type": "number"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesWorkersPipelinesPipeline {
        pub destination: CloudflarePipelinesWorkersPipelinesPipelineDestination,
        ///Indicates the endpoint URL to send traffic.
        pub endpoint: ::std::string::String,
        ///Specifies the pipeline identifier.
        pub id: ::std::string::String,
        ///Defines the name of the pipeline.
        pub name: CloudflarePipelinesWorkersPipelinesPipelineName,
        pub source: ::std::vec::Vec<CloudflarePipelinesWorkersPipelinesPipelineSourceItem>,
        pub version: f64,
    }

    impl CloudflarePipelinesWorkersPipelinesPipeline {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesPipeline {
            Default::default()
        }
    }

    ///`CloudflarePipelinesWorkersPipelinesPipelineDestination`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "batch",
    ///    "compression",
    ///    "format",
    ///    "path",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "batch": {
    ///      "type": "object",
    ///      "required": [
    ///        "max_bytes",
    ///        "max_duration_s",
    ///        "max_rows"
    ///      ],
    ///      "properties": {
    ///        "max_bytes": {
    ///          "description": "Specifies rough maximum size of files.",
    ///          "type": "integer",
    ///          "maximum": 100000000.0,
    ///          "minimum": 1000.0
    ///        },
    ///        "max_duration_s": {
    ///          "description": "Specifies duration to wait to aggregate batches
    /// files.",
    ///          "type": "number",
    ///          "maximum": 300.0,
    ///          "minimum": 0.25
    ///        },
    ///        "max_rows": {
    ///          "description": "Specifies rough maximum number of rows per
    /// file.",
    ///          "type": "integer",
    ///          "maximum": 10000000.0,
    ///          "minimum": 100.0
    ///        }
    ///      }
    ///    },
    ///    "compression": {
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "description": "Specifies the desired compression algorithm and
    /// format.",
    ///          "examples": [
    ///            "gzip"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "none",
    ///            "gzip",
    ///            "deflate"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    "format": {
    ///      "description": "Specifies the format of data to deliver.",
    ///      "type": "string",
    ///      "enum": [
    ///        "json"
    ///      ]
    ///    },
    ///    "path": {
    ///      "examples": [
    ///        {
    ///          "bucket": "bucket",
    ///          "prefix": "base"
    ///        }
    ///      ],
    ///      "type": "object",
    ///      "required": [
    ///        "bucket"
    ///      ],
    ///      "properties": {
    ///        "bucket": {
    ///          "description": "Specifies the R2 Bucket to store files.",
    ///          "examples": [
    ///            "bucket"
    ///          ],
    ///          "type": "string"
    ///        },
    ///        "filename": {
    ///          "description": "Specifies the name pattern to for individual
    /// data files.",
    ///          "examples": [
    ///            "${slug}${extension}"
    ///          ],
    ///          "allOf": [
    ///            {
    ///              "type": "string"
    ///            },
    ///            {
    ///              "type": "string"
    ///            }
    ///          ]
    ///        },
    ///        "filepath": {
    ///          "description": "Specifies the name pattern for directory.",
    ///          "examples": [
    ///            "${date}/${hour}"
    ///          ],
    ///          "type": "string"
    ///        },
    ///        "prefix": {
    ///          "description": "Specifies the base directory within the
    /// bucket.",
    ///          "examples": [
    ///            "base"
    ///          ],
    ///          "type": "string"
    ///        }
    ///      }
    ///    },
    ///    "type": {
    ///      "description": "Specifies the type of destination.",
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
    pub struct CloudflarePipelinesWorkersPipelinesPipelineDestination {
        pub batch: CloudflarePipelinesWorkersPipelinesPipelineDestinationBatch,
        pub compression: CloudflarePipelinesWorkersPipelinesPipelineDestinationCompression,
        ///Specifies the format of data to deliver.
        pub format: CloudflarePipelinesWorkersPipelinesPipelineDestinationFormat,
        pub path: CloudflarePipelinesWorkersPipelinesPipelineDestinationPath,
        ///Specifies the type of destination.
        #[serde(rename = "type")]
        pub type_: CloudflarePipelinesWorkersPipelinesPipelineDestinationType,
    }

    impl CloudflarePipelinesWorkersPipelinesPipelineDestination {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesPipelineDestination {
            Default::default()
        }
    }

    ///`CloudflarePipelinesWorkersPipelinesPipelineDestinationBatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "max_bytes",
    ///    "max_duration_s",
    ///    "max_rows"
    ///  ],
    ///  "properties": {
    ///    "max_bytes": {
    ///      "description": "Specifies rough maximum size of files.",
    ///      "type": "integer",
    ///      "maximum": 100000000.0,
    ///      "minimum": 1000.0
    ///    },
    ///    "max_duration_s": {
    ///      "description": "Specifies duration to wait to aggregate batches
    /// files.",
    ///      "type": "number",
    ///      "maximum": 300.0,
    ///      "minimum": 0.25
    ///    },
    ///    "max_rows": {
    ///      "description": "Specifies rough maximum number of rows per file.",
    ///      "type": "integer",
    ///      "maximum": 10000000.0,
    ///      "minimum": 100.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesWorkersPipelinesPipelineDestinationBatch {
        ///Specifies rough maximum size of files.
        pub max_bytes: i64,
        pub max_duration_s: f64,
        ///Specifies rough maximum number of rows per file.
        pub max_rows: i64,
    }

    impl CloudflarePipelinesWorkersPipelinesPipelineDestinationBatch {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesPipelineDestinationBatch {
            Default::default()
        }
    }

    ///`CloudflarePipelinesWorkersPipelinesPipelineDestinationCompression`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "type": {
    ///      "description": "Specifies the desired compression algorithm and
    /// format.",
    ///      "examples": [
    ///        "gzip"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "none",
    ///        "gzip",
    ///        "deflate"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesWorkersPipelinesPipelineDestinationCompression {
        ///Specifies the desired compression algorithm and format.
        #[serde(rename = "type")]
        pub type_: CloudflarePipelinesWorkersPipelinesPipelineDestinationCompressionType,
    }

    impl CloudflarePipelinesWorkersPipelinesPipelineDestinationCompression {
        pub fn builder(
        ) -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesPipelineDestinationCompression {
            Default::default()
        }
    }

    ///`CloudflarePipelinesWorkersPipelinesPipelineDestinationPath`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "bucket": "bucket",
    ///      "prefix": "base"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "bucket"
    ///  ],
    ///  "properties": {
    ///    "bucket": {
    ///      "description": "Specifies the R2 Bucket to store files.",
    ///      "examples": [
    ///        "bucket"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "filename": {
    ///      "description": "Specifies the name pattern to for individual data
    /// files.",
    ///      "examples": [
    ///        "${slug}${extension}"
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "type": "string"
    ///        },
    ///        {
    ///          "type": "string"
    ///        }
    ///      ]
    ///    },
    ///    "filepath": {
    ///      "description": "Specifies the name pattern for directory.",
    ///      "examples": [
    ///        "${date}/${hour}"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "prefix": {
    ///      "description": "Specifies the base directory within the bucket.",
    ///      "examples": [
    ///        "base"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflarePipelinesWorkersPipelinesPipelineDestinationPath {
        ///Specifies the R2 Bucket to store files.
        pub bucket: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filename: ::std::option::Option<::std::string::String>,
        ///Specifies the name pattern for directory.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filepath: ::std::option::Option<::std::string::String>,
        ///Specifies the base directory within the bucket.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub prefix: ::std::option::Option<::std::string::String>,
    }

    impl CloudflarePipelinesWorkersPipelinesPipelineDestinationPath {
        pub fn builder() -> crate::cloudflare::builder::CloudflarePipelinesWorkersPipelinesPipelineDestinationPath {
            Default::default()
        }
    }

    ///Specifies the public ID of the pipeline.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the public ID of the pipeline.",
    ///  "examples": [
    ///    "043e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CloudflarePipelinesWorkersPipelinesPipelineId(::std::string::String);

    impl ::std::ops::Deref for CloudflarePipelinesWorkersPipelinesPipelineId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CloudflarePipelinesWorkersPipelinesPipelineId> for ::std::string::String {
        fn from(value: CloudflarePipelinesWorkersPipelinesPipelineId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CloudflarePipelinesWorkersPipelinesPipelineId {
        type Err = crate::cloudflare::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudflarePipelinesWorkersPipelinesPipelineId {
        type Error = crate::cloudflare::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CloudflarePipelinesWorkersPipelinesPipelineId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::cloudflare::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Defines the name of the pipeline.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the name of the pipeline.",
    ///  "examples": [
    ///    "sample_pipeline"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 128,
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CloudflarePipelinesWorkersPipelinesPipelineName(::std::string::String);

    impl ::std::ops::Deref for CloudflarePipelinesWorkersPipelinesPipelineName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CloudflarePipelinesWorkersPipelinesPipelineName>
        for ::std::string::String
    {
        fn from(value: CloudflarePipelinesWorkersPipelinesPipelineName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CloudflarePipelinesWorkersPipelinesPipelineName {
        type Err = crate::cloudflare::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            if value.chars().count() > 128usize {
                return Err("longer than 128 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudflarePipelinesWorkersPipelinesPipelineName {
        type Error = crate::cloudflare::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CloudflarePipelinesWorkersPipelinesPipelineName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::cloudflare::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CloudflarePipelinesWorkersPipelinesPipelineSourceItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/
    /// cloudflare-pipelines_workers_pipelines_http_source"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/
    /// cloudflare-pipelines_workers_pipelines_binding_source"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum CloudflarePipelinesWorkersPipelinesPipelineSourceItem {
        HttpSource(CloudflarePipelinesWorkersPipelinesHttpSource),
        BindingSource(CloudflarePipelinesWorkersPipelinesBindingSource),
    }

    impl ::std::convert::From<CloudflarePipelinesWorkersPipelinesHttpSource>
        for CloudflarePipelinesWorkersPipelinesPipelineSourceItem
    {
        fn from(value: CloudflarePipelinesWorkersPipelinesHttpSource) -> Self {
            Self::HttpSource(value)
        }
    }

    impl ::std::convert::From<CloudflarePipelinesWorkersPipelinesBindingSource>
        for CloudflarePipelinesWorkersPipelinesPipelineSourceItem
    {
        fn from(value: CloudflarePipelinesWorkersPipelinesBindingSource) -> Self {
            Self::BindingSource(value)
        }
    }

    ///Specifies the publid ID of the sink.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the publid ID of the sink.",
    ///  "examples": [
    ///    "0223105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CloudflarePipelinesWorkersPipelinesSinkId(::std::string::String);

    impl ::std::ops::Deref for CloudflarePipelinesWorkersPipelinesSinkId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CloudflarePipelinesWorkersPipelinesSinkId> for ::std::string::String {
        fn from(value: CloudflarePipelinesWorkersPipelinesSinkId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CloudflarePipelinesWorkersPipelinesSinkId {
        type Err = crate::cloudflare::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudflarePipelinesWorkersPipelinesSinkId {
        type Error = crate::cloudflare::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CloudflarePipelinesWorkersPipelinesSinkId {
        type Error = crate::cloudflare::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CloudflarePipelinesWorkersPipelinesSinkId {
        type Error = crate::cloudflare::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CloudflarePipelinesWorkersPipelinesSinkId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::cloudflare::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Specifies the public ID of the stream.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the public ID of the stream.",
    ///  "examples": [
    ///    "033e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CloudflarePipelinesWorkersPipelinesStreamId(::std::string::String);

    impl ::std::ops::Deref for CloudflarePipelinesWorkersPipelinesStreamId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CloudflarePipelinesWorkersPipelinesStreamId> for ::std::string::String {
        fn from(value: CloudflarePipelinesWorkersPipelinesStreamId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CloudflarePipelinesWorkersPipelinesStreamId {
        type Err = crate::cloudflare::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CloudflarePipelinesWorkersPipelinesStreamId {
        type Error = crate::cloudflare::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::cloudflare::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CloudflarePipelinesWorkersPipelinesStreamId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::cloudflare::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CloudflareTunnelConfigurationPutConfigurationBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "config": {
    ///      "$ref": "#/components/schemas/tunnel_config"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflareTunnelConfigurationPutConfigurationBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub config: ::std::option::Option<TunnelConfig>,
    }

    impl ::std::default::Default for CloudflareTunnelConfigurationPutConfigurationBody {
        fn default() -> Self {
            Self {
                config: Default::default(),
            }
        }
    }

    impl CloudflareTunnelConfigurationPutConfigurationBody {
        pub fn builder() -> crate::cloudflare::builder::CloudflareTunnelConfigurationPutConfigurationBody {
            Default::default()
        }
    }

    ///`CloudflareTunnelGetACloudflareTunnelManagementTokenBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "resources"
    ///  ],
    ///  "properties": {
    ///    "resources": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/tunnel_management-resources"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflareTunnelGetACloudflareTunnelManagementTokenBody {
        pub resources: ::std::vec::Vec<TunnelManagementResources>,
    }

    impl CloudflareTunnelGetACloudflareTunnelManagementTokenBody {
        pub fn builder() -> crate::cloudflare::builder::CloudflareTunnelGetACloudflareTunnelManagementTokenBody {
            Default::default()
        }
    }

    ///`CloudflareTunnelUpdateACloudflareTunnelBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/tunnel_tunnel_name"
    ///    },
    ///    "tunnel_secret": {
    ///      "$ref": "#/components/schemas/tunnel_tunnel_secret"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflareTunnelUpdateACloudflareTunnelBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<TunnelTunnelName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tunnel_secret: ::std::option::Option<TunnelTunnelSecret>,
    }

    impl ::std::default::Default for CloudflareTunnelUpdateACloudflareTunnelBody {
        fn default() -> Self {
            Self {
                name: Default::default(),
                tunnel_secret: Default::default(),
            }
        }
    }

    impl CloudflareTunnelUpdateACloudflareTunnelBody {
        pub fn builder() -> crate::cloudflare::builder::CloudflareTunnelUpdateACloudflareTunnelBody {
            Default::default()
        }
    }

    ///`CloudflareTunnelUpdateAWarpConnectorTunnelBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/tunnel_tunnel_name"
    ///    },
    ///    "tunnel_secret": {
    ///      "$ref": "#/components/schemas/tunnel_tunnel_secret"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflareTunnelUpdateAWarpConnectorTunnelBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<TunnelTunnelName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tunnel_secret: ::std::option::Option<TunnelTunnelSecret>,
    }

    impl ::std::default::Default for CloudflareTunnelUpdateAWarpConnectorTunnelBody {
        fn default() -> Self {
            Self {
                name: Default::default(),
                tunnel_secret: Default::default(),
            }
        }
    }

    impl CloudflareTunnelUpdateAWarpConnectorTunnelBody {
        pub fn builder() -> crate::cloudflare::builder::CloudflareTunnelUpdateAWarpConnectorTunnelBody {
            Default::default()
        }
    }
