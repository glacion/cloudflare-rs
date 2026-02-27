use crate::vectorize::types::*;

        #[derive(Clone, Debug)]
        pub struct VectorizeApiResponseCollection {
            errors: ::std::result::Result<super::VectorizeMessages, ::std::string::String>,
            messages: ::std::result::Result<super::VectorizeMessages, ::std::string::String>,
            result:
                ::std::result::Result<::std::vec::Vec<::serde_json::Value>, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::VectorizeResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl VectorizeApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::serde_json::Value>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeApiResponseCollection>
            for super::VectorizeApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeApiResponseCollection>
            for VectorizeApiResponseCollection
        {
            fn from(value: super::VectorizeApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeApiResponseCommon {
            errors: ::std::result::Result<super::VectorizeMessages, ::std::string::String>,
            messages: ::std::result::Result<super::VectorizeMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::VectorizeApiResponseCommonResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl VectorizeApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeApiResponseCommonResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeApiResponseCommon> for super::VectorizeApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeApiResponseCommon> for VectorizeApiResponseCommon {
            fn from(value: super::VectorizeApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::VectorizeMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl VectorizeApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::VectorizeApiResponseCommonFailureErrorsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<()>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeApiResponseCommonFailure>
            for super::VectorizeApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeApiResponseCommonFailure>
            for VectorizeApiResponseCommonFailure
        {
            fn from(value: super::VectorizeApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl VectorizeApiResponseCommonFailureErrorsItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeApiResponseCommonFailureErrorsItem>
            for super::VectorizeApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeApiResponseCommonFailureErrorsItem>
            for VectorizeApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::VectorizeApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///`VectorizeApiResponseCommonResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {}
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum VectorizeApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Value>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeApiResponseSingle {
            errors: ::std::result::Result<super::VectorizeMessages, ::std::string::String>,
            messages: ::std::result::Result<super::VectorizeMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl VectorizeApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeApiResponseSingle> for super::VectorizeApiResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeApiResponseSingle> for VectorizeApiResponseSingle {
            fn from(value: super::VectorizeApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeCreateIndexRequest {
            config:
                ::std::result::Result<super::VectorizeIndexConfiguration, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::VectorizeIndexDescription>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::VectorizeIndexName, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeCreateIndexRequest {
            fn default() -> Self {
                Self {
                    config: Err("no value supplied for config".to_string()),
                    description: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl VectorizeCreateIndexRequest {
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexConfiguration>,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeIndexDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeCreateIndexRequest> for super::VectorizeCreateIndexRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeCreateIndexRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    config: value.config?,
                    description: value.description?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeCreateIndexRequest> for VectorizeCreateIndexRequest {
            fn from(value: super::VectorizeCreateIndexRequest) -> Self {
                Self {
                    config: Ok(value.config),
                    description: Ok(value.description),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeCreateIndexResponse {
            config: ::std::result::Result<
                ::std::option::Option<super::VectorizeIndexDimensionConfiguration>,
                ::std::string::String,
            >,
            created_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::VectorizeIndexDescription>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::VectorizeIndexName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeCreateIndexResponse {
            fn default() -> Self {
                Self {
                    config: Ok(Default::default()),
                    created_on: Ok(Default::default()),
                    description: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl VectorizeCreateIndexResponse {
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::VectorizeIndexDimensionConfiguration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeIndexDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeIndexName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeCreateIndexResponse> for super::VectorizeCreateIndexResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeCreateIndexResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    config: value.config?,
                    created_on: value.created_on?,
                    description: value.description?,
                    modified_on: value.modified_on?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeCreateIndexResponse> for VectorizeCreateIndexResponse {
            fn from(value: super::VectorizeCreateIndexResponse) -> Self {
                Self {
                    config: Ok(value.config),
                    created_on: Ok(value.created_on),
                    description: Ok(value.description),
                    modified_on: Ok(value.modified_on),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeCreateMetadataIndexRequest {
            index_type: ::std::result::Result<
                super::VectorizeCreateMetadataIndexRequestIndexType,
                ::std::string::String,
            >,
            property_name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeCreateMetadataIndexRequest {
            fn default() -> Self {
                Self {
                    index_type: Err("no value supplied for index_type".to_string()),
                    property_name: Err("no value supplied for property_name".to_string()),
                }
            }
        }

        impl VectorizeCreateMetadataIndexRequest {
            pub fn index_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeCreateMetadataIndexRequestIndexType>,
                T::Error: ::std::fmt::Display,
            {
                self.index_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for index_type: {e}"));
                self
            }
            pub fn property_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.property_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for property_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeCreateMetadataIndexRequest>
            for super::VectorizeCreateMetadataIndexRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeCreateMetadataIndexRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    index_type: value.index_type?,
                    property_name: value.property_name?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeCreateMetadataIndexRequest>
            for VectorizeCreateMetadataIndexRequest
        {
            fn from(value: super::VectorizeCreateMetadataIndexRequest) -> Self {
                Self {
                    index_type: Ok(value.index_type),
                    property_name: Ok(value.property_name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum VectorizeCreateMetadataIndexRequestIndexType {
        #[serde(rename = "string")]
        String,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "boolean")]
        Boolean,
    }

    impl ::std::fmt::Display for VectorizeCreateMetadataIndexRequestIndexType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::String => f.write_str("string"),
                Self::Number => f.write_str("number"),
                Self::Boolean => f.write_str("boolean"),
            }
        }
    }

    impl ::std::str::FromStr for VectorizeCreateMetadataIndexRequestIndexType {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            match value {
                "string" => Ok(Self::String),
                "number" => Ok(Self::Number),
                "boolean" => Ok(Self::Boolean),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeCreateMetadataIndexRequestIndexType {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeCreateMetadataIndexResponse {
            mutation_id: ::std::result::Result<
                ::std::option::Option<super::VectorizeMutationUuid>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeCreateMetadataIndexResponse {
            fn default() -> Self {
                Self {
                    mutation_id: Ok(Default::default()),
                }
            }
        }

        impl VectorizeCreateMetadataIndexResponse {
            pub fn mutation_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeMutationUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.mutation_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mutation_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeCreateMetadataIndexResponse>
            for super::VectorizeCreateMetadataIndexResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeCreateMetadataIndexResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mutation_id: value.mutation_id?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeCreateMetadataIndexResponse>
            for VectorizeCreateMetadataIndexResponse
        {
            fn from(value: super::VectorizeCreateMetadataIndexResponse) -> Self {
                Self {
                    mutation_id: Ok(value.mutation_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeDeleteMetadataIndexRequest {
            property_name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeDeleteMetadataIndexRequest {
            fn default() -> Self {
                Self {
                    property_name: Err("no value supplied for property_name".to_string()),
                }
            }
        }

        impl VectorizeDeleteMetadataIndexRequest {
            pub fn property_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.property_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for property_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeDeleteMetadataIndexRequest>
            for super::VectorizeDeleteMetadataIndexRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeDeleteMetadataIndexRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    property_name: value.property_name?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeDeleteMetadataIndexRequest>
            for VectorizeDeleteMetadataIndexRequest
        {
            fn from(value: super::VectorizeDeleteMetadataIndexRequest) -> Self {
                Self {
                    property_name: Ok(value.property_name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeDeleteMetadataIndexResponse {
            mutation_id: ::std::result::Result<
                ::std::option::Option<super::VectorizeMutationUuid>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeDeleteMetadataIndexResponse {
            fn default() -> Self {
                Self {
                    mutation_id: Ok(Default::default()),
                }
            }
        }

        impl VectorizeDeleteMetadataIndexResponse {
            pub fn mutation_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeMutationUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.mutation_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mutation_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeDeleteMetadataIndexResponse>
            for super::VectorizeDeleteMetadataIndexResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeDeleteMetadataIndexResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mutation_id: value.mutation_id?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeDeleteMetadataIndexResponse>
            for VectorizeDeleteMetadataIndexResponse
        {
            fn from(value: super::VectorizeDeleteMetadataIndexResponse) -> Self {
                Self {
                    mutation_id: Ok(value.mutation_id),
                }
            }
        }

    ///Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct VectorizeIdentifier(::std::string::String);

    impl ::std::ops::Deref for VectorizeIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeIdentifier> for ::std::string::String {
        fn from(value: VectorizeIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for VectorizeIdentifier {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for VectorizeIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::vectorize::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Specifies the type of configuration to use for the index.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the type of configuration to use for the
    /// index.",
    ///  "oneOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/vectorize_index-dimension-configuration"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/vectorize_index-preset-configuration"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum VectorizeIndexConfiguration {
        DimensionConfiguration(VectorizeIndexDimensionConfiguration),
        PresetConfiguration(VectorizeIndexPresetConfiguration),
    }

    impl ::std::convert::From<VectorizeIndexDimensionConfiguration> for VectorizeIndexConfiguration {
        fn from(value: VectorizeIndexDimensionConfiguration) -> Self {
            Self::DimensionConfiguration(value)
        }
    }

    impl ::std::convert::From<VectorizeIndexPresetConfiguration> for VectorizeIndexConfiguration {
        fn from(value: VectorizeIndexPresetConfiguration) -> Self {
            Self::PresetConfiguration(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexDeleteVectorsByIdRequest {
            ids: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexDeleteVectorsByIdRequest {
            fn default() -> Self {
                Self {
                    ids: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexDeleteVectorsByIdRequest {
            pub fn ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.ids = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ids: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexDeleteVectorsByIdRequest>
            for super::VectorizeIndexDeleteVectorsByIdRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexDeleteVectorsByIdRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { ids: value.ids? })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexDeleteVectorsByIdRequest>
            for VectorizeIndexDeleteVectorsByIdRequest
        {
            fn from(value: super::VectorizeIndexDeleteVectorsByIdRequest) -> Self {
                Self { ids: Ok(value.ids) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexDeleteVectorsByIdResponse {
            count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            ids: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexDeleteVectorsByIdResponse {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    ids: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexDeleteVectorsByIdResponse {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.ids = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ids: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexDeleteVectorsByIdResponse>
            for super::VectorizeIndexDeleteVectorsByIdResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexDeleteVectorsByIdResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    ids: value.ids?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexDeleteVectorsByIdResponse>
            for VectorizeIndexDeleteVectorsByIdResponse
        {
            fn from(value: super::VectorizeIndexDeleteVectorsByIdResponse) -> Self {
                Self {
                    count: Ok(value.count),
                    ids: Ok(value.ids),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexDeleteVectorsByIdV2Response {
            mutation_id: ::std::result::Result<
                ::std::option::Option<super::VectorizeMutationUuid>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexDeleteVectorsByIdV2Response {
            fn default() -> Self {
                Self {
                    mutation_id: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexDeleteVectorsByIdV2Response {
            pub fn mutation_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeMutationUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.mutation_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mutation_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexDeleteVectorsByIdV2Response>
            for super::VectorizeIndexDeleteVectorsByIdV2Response
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexDeleteVectorsByIdV2Response,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mutation_id: value.mutation_id?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexDeleteVectorsByIdV2Response>
            for VectorizeIndexDeleteVectorsByIdV2Response
        {
            fn from(value: super::VectorizeIndexDeleteVectorsByIdV2Response) -> Self {
                Self {
                    mutation_id: Ok(value.mutation_id),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct VectorizeIndexDescription(pub ::std::string::String);

    impl ::std::ops::Deref for VectorizeIndexDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeIndexDescription> for ::std::string::String {
        fn from(value: VectorizeIndexDescription) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for VectorizeIndexDescription {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for VectorizeIndexDescription {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for VectorizeIndexDescription {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexDimensionConfiguration {
            dimensions:
                ::std::result::Result<super::VectorizeIndexDimensions, ::std::string::String>,
            metric: ::std::result::Result<super::VectorizeIndexMetric, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeIndexDimensionConfiguration {
            fn default() -> Self {
                Self {
                    dimensions: Err("no value supplied for dimensions".to_string()),
                    metric: Err("no value supplied for metric".to_string()),
                }
            }
        }

        impl VectorizeIndexDimensionConfiguration {
            pub fn dimensions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexDimensions>,
                T::Error: ::std::fmt::Display,
            {
                self.dimensions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dimensions: {e}"));
                self
            }
            pub fn metric<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexMetric>,
                T::Error: ::std::fmt::Display,
            {
                self.metric = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metric: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexDimensionConfiguration>
            for super::VectorizeIndexDimensionConfiguration
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexDimensionConfiguration,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dimensions: value.dimensions?,
                    metric: value.metric?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexDimensionConfiguration>
            for VectorizeIndexDimensionConfiguration
        {
            fn from(value: super::VectorizeIndexDimensionConfiguration) -> Self {
                Self {
                    dimensions: Ok(value.dimensions),
                    metric: Ok(value.metric),
                }
            }
        }

    ///Specifies the number of dimensions for the index
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the number of dimensions for the index",
    ///  "examples": [
    ///    768
    ///  ],
    ///  "type": "integer",
    ///  "maximum": 1536.0,
    ///  "minimum": 1.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct VectorizeIndexDimensions(pub ::std::num::NonZeroU64);

    impl ::std::ops::Deref for VectorizeIndexDimensions {
        type Target = ::std::num::NonZeroU64;
        fn deref(&self) -> &::std::num::NonZeroU64 {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeIndexDimensions> for ::std::num::NonZeroU64 {
        fn from(value: VectorizeIndexDimensions) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::num::NonZeroU64> for VectorizeIndexDimensions {
        fn from(value: ::std::num::NonZeroU64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for VectorizeIndexDimensions {
        type Err = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeIndexDimensions {
        type Error = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for VectorizeIndexDimensions {
        type Error = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for VectorizeIndexDimensions {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexGetVectorsByIdRequest {
            ids: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexGetVectorsByIdRequest {
            fn default() -> Self {
                Self {
                    ids: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexGetVectorsByIdRequest {
            pub fn ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.ids = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ids: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexGetVectorsByIdRequest>
            for super::VectorizeIndexGetVectorsByIdRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexGetVectorsByIdRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { ids: value.ids? })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexGetVectorsByIdRequest>
            for VectorizeIndexGetVectorsByIdRequest
        {
            fn from(value: super::VectorizeIndexGetVectorsByIdRequest) -> Self {
                Self { ids: Ok(value.ids) }
            }
        }

    ///Array of vectors with matching ids.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Array of vectors with matching ids.",
    ///  "examples": [
    ///    [
    ///      {
    ///        "id": "some-vector-id",
    ///        "metadata": {
    ///          "another-key": "another-value",
    ///          "customer-id": 442
    ///        },
    ///        "values": [
    ///          0.812,
    ///          0.621,
    ///          0.261
    ///        ]
    ///      },
    ///      {
    ///        "id": "other-vector-id",
    ///        "metadata": {
    ///          "another-key": "with-a-value",
    ///          "customer-id": 2151
    ///        },
    ///        "namespace": "namespaced",
    ///        "values": [
    ///          0.961,
    ///          0.751,
    ///          0.661
    ///        ]
    ///      }
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "properties": {
    ///      "id": {
    ///        "$ref": "#/components/schemas/vectorize_vector-identifier"
    ///      },
    ///      "metadata": {
    ///        "type": "object"
    ///      },
    ///      "namespace": {
    ///        "type": [
    ///          "string",
    ///          "null"
    ///        ]
    ///      },
    ///      "values": {
    ///        "type": "array",
    ///        "items": {
    ///          "type": "number"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct VectorizeIndexGetVectorsByIdResponse(
        pub ::std::vec::Vec<VectorizeIndexGetVectorsByIdResponseItem>,
    );

    impl ::std::ops::Deref for VectorizeIndexGetVectorsByIdResponse {
        type Target = ::std::vec::Vec<VectorizeIndexGetVectorsByIdResponseItem>;
        fn deref(&self) -> &::std::vec::Vec<VectorizeIndexGetVectorsByIdResponseItem> {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeIndexGetVectorsByIdResponse>
        for ::std::vec::Vec<VectorizeIndexGetVectorsByIdResponseItem>
    {
        fn from(value: VectorizeIndexGetVectorsByIdResponse) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<VectorizeIndexGetVectorsByIdResponseItem>>
        for VectorizeIndexGetVectorsByIdResponse
    {
        fn from(value: ::std::vec::Vec<VectorizeIndexGetVectorsByIdResponseItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexGetVectorsByIdResponseItem {
            id: ::std::result::Result<
                ::std::option::Option<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
            metadata: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            namespace: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            values: ::std::result::Result<::std::vec::Vec<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeIndexGetVectorsByIdResponseItem {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    metadata: Ok(Default::default()),
                    namespace: Ok(Default::default()),
                    values: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexGetVectorsByIdResponseItem {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn namespace<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace: {e}"));
                self
            }
            pub fn values<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.values = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for values: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexGetVectorsByIdResponseItem>
            for super::VectorizeIndexGetVectorsByIdResponseItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexGetVectorsByIdResponseItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    metadata: value.metadata?,
                    namespace: value.namespace?,
                    values: value.values?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexGetVectorsByIdResponseItem>
            for VectorizeIndexGetVectorsByIdResponseItem
        {
            fn from(value: super::VectorizeIndexGetVectorsByIdResponseItem) -> Self {
                Self {
                    id: Ok(value.id),
                    metadata: Ok(value.metadata),
                    namespace: Ok(value.namespace),
                    values: Ok(value.values),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexInfoResponse {
            dimensions: ::std::result::Result<
                ::std::option::Option<super::VectorizeIndexDimensions>,
                ::std::string::String,
            >,
            processed_up_to_datetime: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            processed_up_to_mutation: ::std::result::Result<
                ::std::option::Option<super::VectorizeMutationUuid>,
                ::std::string::String,
            >,
            vector_count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeIndexInfoResponse {
            fn default() -> Self {
                Self {
                    dimensions: Ok(Default::default()),
                    processed_up_to_datetime: Ok(Default::default()),
                    processed_up_to_mutation: Ok(Default::default()),
                    vector_count: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexInfoResponse {
            pub fn dimensions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeIndexDimensions>>,
                T::Error: ::std::fmt::Display,
            {
                self.dimensions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dimensions: {e}"));
                self
            }
            pub fn processed_up_to_datetime<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.processed_up_to_datetime = value.try_into().map_err(|e| {
                    format!("error converting supplied value for processed_up_to_datetime: {e}")
                });
                self
            }
            pub fn processed_up_to_mutation<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeMutationUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.processed_up_to_mutation = value.try_into().map_err(|e| {
                    format!("error converting supplied value for processed_up_to_mutation: {e}")
                });
                self
            }
            pub fn vector_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.vector_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vector_count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexInfoResponse> for super::VectorizeIndexInfoResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexInfoResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dimensions: value.dimensions?,
                    processed_up_to_datetime: value.processed_up_to_datetime?,
                    processed_up_to_mutation: value.processed_up_to_mutation?,
                    vector_count: value.vector_count?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexInfoResponse> for VectorizeIndexInfoResponse {
            fn from(value: super::VectorizeIndexInfoResponse) -> Self {
                Self {
                    dimensions: Ok(value.dimensions),
                    processed_up_to_datetime: Ok(value.processed_up_to_datetime),
                    processed_up_to_mutation: Ok(value.processed_up_to_mutation),
                    vector_count: Ok(value.vector_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexInsertResponse {
            count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            ids: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexInsertResponse {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    ids: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexInsertResponse {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.ids = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ids: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexInsertResponse> for super::VectorizeIndexInsertResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexInsertResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    ids: value.ids?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexInsertResponse> for VectorizeIndexInsertResponse {
            fn from(value: super::VectorizeIndexInsertResponse) -> Self {
                Self {
                    count: Ok(value.count),
                    ids: Ok(value.ids),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexInsertV2Response {
            mutation_id: ::std::result::Result<
                ::std::option::Option<super::VectorizeMutationUuid>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexInsertV2Response {
            fn default() -> Self {
                Self {
                    mutation_id: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexInsertV2Response {
            pub fn mutation_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeMutationUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.mutation_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mutation_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexInsertV2Response>
            for super::VectorizeIndexInsertV2Response
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexInsertV2Response,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mutation_id: value.mutation_id?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexInsertV2Response>
            for VectorizeIndexInsertV2Response
        {
            fn from(value: super::VectorizeIndexInsertV2Response) -> Self {
                Self {
                    mutation_id: Ok(value.mutation_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexListVectorsResponse {
            count: ::std::result::Result<i64, ::std::string::String>,
            cursor_expiration_timestamp: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            is_truncated: ::std::result::Result<bool, ::std::string::String>,
            next_cursor: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            total_count: ::std::result::Result<i64, ::std::string::String>,
            vectors: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeVectorListItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexListVectorsResponse {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    cursor_expiration_timestamp: Ok(Default::default()),
                    is_truncated: Err("no value supplied for is_truncated".to_string()),
                    next_cursor: Ok(Default::default()),
                    total_count: Err("no value supplied for total_count".to_string()),
                    vectors: Err("no value supplied for vectors".to_string()),
                }
            }
        }

        impl VectorizeIndexListVectorsResponse {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn cursor_expiration_timestamp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.cursor_expiration_timestamp = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cursor_expiration_timestamp: {e}")
                });
                self
            }
            pub fn is_truncated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.is_truncated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for is_truncated: {e}"));
                self
            }
            pub fn next_cursor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.next_cursor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for next_cursor: {e}"));
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_count: {e}"));
                self
            }
            pub fn vectors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VectorizeVectorListItem>>,
                T::Error: ::std::fmt::Display,
            {
                self.vectors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vectors: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexListVectorsResponse>
            for super::VectorizeIndexListVectorsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexListVectorsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    cursor_expiration_timestamp: value.cursor_expiration_timestamp?,
                    is_truncated: value.is_truncated?,
                    next_cursor: value.next_cursor?,
                    total_count: value.total_count?,
                    vectors: value.vectors?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexListVectorsResponse>
            for VectorizeIndexListVectorsResponse
        {
            fn from(value: super::VectorizeIndexListVectorsResponse) -> Self {
                Self {
                    count: Ok(value.count),
                    cursor_expiration_timestamp: Ok(value.cursor_expiration_timestamp),
                    is_truncated: Ok(value.is_truncated),
                    next_cursor: Ok(value.next_cursor),
                    total_count: Ok(value.total_count),
                    vectors: Ok(value.vectors),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum VectorizeIndexMetric {
        #[serde(rename = "cosine")]
        Cosine,
        #[serde(rename = "euclidean")]
        Euclidean,
        #[serde(rename = "dot-product")]
        DotProduct,
    }

    impl ::std::fmt::Display for VectorizeIndexMetric {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Cosine => f.write_str("cosine"),
                Self::Euclidean => f.write_str("euclidean"),
                Self::DotProduct => f.write_str("dot-product"),
            }
        }
    }

    impl ::std::str::FromStr for VectorizeIndexMetric {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            match value {
                "cosine" => Ok(Self::Cosine),
                "euclidean" => Ok(Self::Euclidean),
                "dot-product" => Ok(Self::DotProduct),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeIndexMetric {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeIndexMetric {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeIndexMetric {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`VectorizeIndexName`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "example-index"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^([a-z]+[a-z0-9_-]*[a-z0-9]+)$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct VectorizeIndexName(::std::string::String);

    impl ::std::ops::Deref for VectorizeIndexName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeIndexName> for ::std::string::String {
        fn from(value: VectorizeIndexName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for VectorizeIndexName {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^([a-z]+[a-z0-9_-]*[a-z0-9]+)$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^([a-z]+[a-z0-9_-]*[a-z0-9]+)$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeIndexName {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeIndexName {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeIndexName {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for VectorizeIndexName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::vectorize::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexPresetConfiguration {
            preset: ::std::result::Result<super::VectorizeIndexPreset, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeIndexPresetConfiguration {
            fn default() -> Self {
                Self {
                    preset: Err("no value supplied for preset".to_string()),
                }
            }
        }

        impl VectorizeIndexPresetConfiguration {
            pub fn preset<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexPreset>,
                T::Error: ::std::fmt::Display,
            {
                self.preset = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for preset: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexPresetConfiguration>
            for super::VectorizeIndexPresetConfiguration
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexPresetConfiguration,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    preset: value.preset?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexPresetConfiguration>
            for VectorizeIndexPresetConfiguration
        {
            fn from(value: super::VectorizeIndexPresetConfiguration) -> Self {
                Self {
                    preset: Ok(value.preset),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexQueryRequest {
            filter: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            return_metadata:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            return_values:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            top_k: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            vector: ::std::result::Result<::std::vec::Vec<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeIndexQueryRequest {
            fn default() -> Self {
                Self {
                    filter: Ok(Default::default()),
                    return_metadata: Ok(Default::default()),
                    return_values: Ok(Default::default()),
                    top_k: Ok(Default::default()),
                    vector: Err("no value supplied for vector".to_string()),
                }
            }
        }

        impl VectorizeIndexQueryRequest {
            pub fn filter<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.filter = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filter: {e}"));
                self
            }
            pub fn return_metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.return_metadata = value.try_into().map_err(|e| {
                    format!("error converting supplied value for return_metadata: {e}")
                });
                self
            }
            pub fn return_values<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.return_values = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for return_values: {e}"));
                self
            }
            pub fn top_k<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.top_k = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for top_k: {e}"));
                self
            }
            pub fn vector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.vector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vector: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexQueryRequest> for super::VectorizeIndexQueryRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexQueryRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    filter: value.filter?,
                    return_metadata: value.return_metadata?,
                    return_values: value.return_values?,
                    top_k: value.top_k?,
                    vector: value.vector?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexQueryRequest> for VectorizeIndexQueryRequest {
            fn from(value: super::VectorizeIndexQueryRequest) -> Self {
                Self {
                    filter: Ok(value.filter),
                    return_metadata: Ok(value.return_metadata),
                    return_values: Ok(value.return_values),
                    top_k: Ok(value.top_k),
                    vector: Ok(value.vector),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexQueryResponse {
            count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            matches: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeIndexQueryResponseMatchesItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexQueryResponse {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    matches: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexQueryResponse {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn matches<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::VectorizeIndexQueryResponseMatchesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.matches = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for matches: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexQueryResponse> for super::VectorizeIndexQueryResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexQueryResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    matches: value.matches?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexQueryResponse> for VectorizeIndexQueryResponse {
            fn from(value: super::VectorizeIndexQueryResponse) -> Self {
                Self {
                    count: Ok(value.count),
                    matches: Ok(value.matches),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexQueryResponseMatchesItem {
            id: ::std::result::Result<
                ::std::option::Option<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
            metadata: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            score: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            values: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<f64>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexQueryResponseMatchesItem {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    metadata: Ok(Default::default()),
                    score: Ok(Default::default()),
                    values: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexQueryResponseMatchesItem {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn score<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.score = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for score: {e}"));
                self
            }
            pub fn values<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::vec::Vec<f64>>>,
                T::Error: ::std::fmt::Display,
            {
                self.values = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for values: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexQueryResponseMatchesItem>
            for super::VectorizeIndexQueryResponseMatchesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexQueryResponseMatchesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    metadata: value.metadata?,
                    score: value.score?,
                    values: value.values?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexQueryResponseMatchesItem>
            for VectorizeIndexQueryResponseMatchesItem
        {
            fn from(value: super::VectorizeIndexQueryResponseMatchesItem) -> Self {
                Self {
                    id: Ok(value.id),
                    metadata: Ok(value.metadata),
                    score: Ok(value.score),
                    values: Ok(value.values),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexQueryV2Request {
            filter: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            return_metadata: ::std::result::Result<
                ::std::option::Option<super::VectorizeIndexQueryV2RequestReturnMetadata>,
                ::std::string::String,
            >,
            return_values:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            top_k: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            vector: ::std::result::Result<::std::vec::Vec<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeIndexQueryV2Request {
            fn default() -> Self {
                Self {
                    filter: Ok(Default::default()),
                    return_metadata: Ok(Default::default()),
                    return_values: Ok(Default::default()),
                    top_k: Ok(Default::default()),
                    vector: Err("no value supplied for vector".to_string()),
                }
            }
        }

        impl VectorizeIndexQueryV2Request {
            pub fn filter<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.filter = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filter: {e}"));
                self
            }
            pub fn return_metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::VectorizeIndexQueryV2RequestReturnMetadata>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.return_metadata = value.try_into().map_err(|e| {
                    format!("error converting supplied value for return_metadata: {e}")
                });
                self
            }
            pub fn return_values<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.return_values = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for return_values: {e}"));
                self
            }
            pub fn top_k<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.top_k = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for top_k: {e}"));
                self
            }
            pub fn vector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.vector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for vector: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexQueryV2Request> for super::VectorizeIndexQueryV2Request {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexQueryV2Request,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    filter: value.filter?,
                    return_metadata: value.return_metadata?,
                    return_values: value.return_values?,
                    top_k: value.top_k?,
                    vector: value.vector?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexQueryV2Request> for VectorizeIndexQueryV2Request {
            fn from(value: super::VectorizeIndexQueryV2Request) -> Self {
                Self {
                    filter: Ok(value.filter),
                    return_metadata: Ok(value.return_metadata),
                    return_values: Ok(value.return_values),
                    top_k: Ok(value.top_k),
                    vector: Ok(value.vector),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum VectorizeIndexQueryV2RequestReturnMetadata {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "indexed")]
        Indexed,
        #[serde(rename = "all")]
        All,
    }

    impl ::std::fmt::Display for VectorizeIndexQueryV2RequestReturnMetadata {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::None => f.write_str("none"),
                Self::Indexed => f.write_str("indexed"),
                Self::All => f.write_str("all"),
            }
        }
    }

    impl ::std::str::FromStr for VectorizeIndexQueryV2RequestReturnMetadata {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            match value {
                "none" => Ok(Self::None),
                "indexed" => Ok(Self::Indexed),
                "all" => Ok(Self::All),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeIndexQueryV2RequestReturnMetadata {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeIndexQueryV2RequestReturnMetadata {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexQueryV2Response {
            count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            matches: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeIndexQueryV2ResponseMatchesItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexQueryV2Response {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    matches: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexQueryV2Response {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn matches<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::VectorizeIndexQueryV2ResponseMatchesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.matches = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for matches: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexQueryV2Response>
            for super::VectorizeIndexQueryV2Response
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexQueryV2Response,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    matches: value.matches?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexQueryV2Response> for VectorizeIndexQueryV2Response {
            fn from(value: super::VectorizeIndexQueryV2Response) -> Self {
                Self {
                    count: Ok(value.count),
                    matches: Ok(value.matches),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexQueryV2ResponseMatchesItem {
            id: ::std::result::Result<
                ::std::option::Option<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
            metadata: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            namespace: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            score: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            values: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<f64>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexQueryV2ResponseMatchesItem {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    metadata: Ok(Default::default()),
                    namespace: Ok(Default::default()),
                    score: Ok(Default::default()),
                    values: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexQueryV2ResponseMatchesItem {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn namespace<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace: {e}"));
                self
            }
            pub fn score<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.score = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for score: {e}"));
                self
            }
            pub fn values<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::vec::Vec<f64>>>,
                T::Error: ::std::fmt::Display,
            {
                self.values = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for values: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexQueryV2ResponseMatchesItem>
            for super::VectorizeIndexQueryV2ResponseMatchesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexQueryV2ResponseMatchesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    metadata: value.metadata?,
                    namespace: value.namespace?,
                    score: value.score?,
                    values: value.values?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexQueryV2ResponseMatchesItem>
            for VectorizeIndexQueryV2ResponseMatchesItem
        {
            fn from(value: super::VectorizeIndexQueryV2ResponseMatchesItem) -> Self {
                Self {
                    id: Ok(value.id),
                    metadata: Ok(value.metadata),
                    namespace: Ok(value.namespace),
                    score: Ok(value.score),
                    values: Ok(value.values),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexUpsertResponse {
            count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            ids: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeVectorIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexUpsertResponse {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    ids: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexUpsertResponse {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VectorizeVectorIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.ids = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ids: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexUpsertResponse> for super::VectorizeIndexUpsertResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexUpsertResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    ids: value.ids?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexUpsertResponse> for VectorizeIndexUpsertResponse {
            fn from(value: super::VectorizeIndexUpsertResponse) -> Self {
                Self {
                    count: Ok(value.count),
                    ids: Ok(value.ids),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeIndexUpsertV2Response {
            mutation_id: ::std::result::Result<
                ::std::option::Option<super::VectorizeMutationUuid>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeIndexUpsertV2Response {
            fn default() -> Self {
                Self {
                    mutation_id: Ok(Default::default()),
                }
            }
        }

        impl VectorizeIndexUpsertV2Response {
            pub fn mutation_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VectorizeMutationUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.mutation_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mutation_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeIndexUpsertV2Response>
            for super::VectorizeIndexUpsertV2Response
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeIndexUpsertV2Response,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mutation_id: value.mutation_id?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeIndexUpsertV2Response>
            for VectorizeIndexUpsertV2Response
        {
            fn from(value: super::VectorizeIndexUpsertV2Response) -> Self {
                Self {
                    mutation_id: Ok(value.mutation_id),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum VectorizeInsertVectorUnparsableBehavior {
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "discard")]
        Discard,
    }

    impl ::std::fmt::Display for VectorizeInsertVectorUnparsableBehavior {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Error => f.write_str("error"),
                Self::Discard => f.write_str("discard"),
            }
        }
    }

    impl ::std::str::FromStr for VectorizeInsertVectorUnparsableBehavior {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            match value {
                "error" => Ok(Self::Error),
                "discard" => Ok(Self::Discard),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeInsertVectorUnparsableBehavior {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeInsertVectorUnparsableBehavior {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeInsertVectorUnparsableBehavior {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeListMetadataIndexResponse {
            metadata_indexes: ::std::result::Result<
                ::std::vec::Vec<super::VectorizeListMetadataIndexResponseMetadataIndexesItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeListMetadataIndexResponse {
            fn default() -> Self {
                Self {
                    metadata_indexes: Ok(Default::default()),
                }
            }
        }

        impl VectorizeListMetadataIndexResponse {
            pub fn metadata_indexes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::VectorizeListMetadataIndexResponseMetadataIndexesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.metadata_indexes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for metadata_indexes: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeListMetadataIndexResponse>
            for super::VectorizeListMetadataIndexResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeListMetadataIndexResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    metadata_indexes: value.metadata_indexes?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeListMetadataIndexResponse>
            for VectorizeListMetadataIndexResponse
        {
            fn from(value: super::VectorizeListMetadataIndexResponse) -> Self {
                Self {
                    metadata_indexes: Ok(value.metadata_indexes),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeListMetadataIndexResponseMetadataIndexesItem {
            index_type: ::std::result::Result<
                ::std::option::Option<
                    super::VectorizeListMetadataIndexResponseMetadataIndexesItemIndexType,
                >,
                ::std::string::String,
            >,
            property_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for VectorizeListMetadataIndexResponseMetadataIndexesItem {
            fn default() -> Self {
                Self {
                    index_type: Ok(Default::default()),
                    property_name: Ok(Default::default()),
                }
            }
        }

        impl VectorizeListMetadataIndexResponseMetadataIndexesItem {
            pub fn index_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::VectorizeListMetadataIndexResponseMetadataIndexesItemIndexType,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.index_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for index_type: {e}"));
                self
            }
            pub fn property_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.property_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for property_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeListMetadataIndexResponseMetadataIndexesItem>
            for super::VectorizeListMetadataIndexResponseMetadataIndexesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeListMetadataIndexResponseMetadataIndexesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    index_type: value.index_type?,
                    property_name: value.property_name?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeListMetadataIndexResponseMetadataIndexesItem>
            for VectorizeListMetadataIndexResponseMetadataIndexesItem
        {
            fn from(value: super::VectorizeListMetadataIndexResponseMetadataIndexesItem) -> Self {
                Self {
                    index_type: Ok(value.index_type),
                    property_name: Ok(value.property_name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum VectorizeListMetadataIndexResponseMetadataIndexesItemIndexType {
        #[serde(rename = "string")]
        String,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "boolean")]
        Boolean,
    }

    impl ::std::fmt::Display for VectorizeListMetadataIndexResponseMetadataIndexesItemIndexType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::String => f.write_str("string"),
                Self::Number => f.write_str("number"),
                Self::Boolean => f.write_str("boolean"),
            }
        }
    }

    impl ::std::str::FromStr for VectorizeListMetadataIndexResponseMetadataIndexesItemIndexType {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            match value {
                "string" => Ok(Self::String),
                "number" => Ok(Self::Number),
                "boolean" => Ok(Self::Boolean),
                _ => Err("invalid value".into()),
            }
        }
    }

    ///`VectorizeMessages`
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
    ///      "message": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct VectorizeMessages(pub ::std::vec::Vec<VectorizeMessagesItem>);

    impl ::std::ops::Deref for VectorizeMessages {
        type Target = ::std::vec::Vec<VectorizeMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<VectorizeMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeMessages> for ::std::vec::Vec<VectorizeMessagesItem> {
        fn from(value: VectorizeMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<VectorizeMessagesItem>> for VectorizeMessages {
        fn from(value: ::std::vec::Vec<VectorizeMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl VectorizeMessagesItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeMessagesItem> for super::VectorizeMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeMessagesItem> for VectorizeMessagesItem {
            fn from(value: super::VectorizeMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///The unique identifier for the async mutation operation containing the
    /// changeset.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier for the async mutation operation
    /// containing the changeset.",
    ///  "examples": [
    ///    "0000aaaa-11bb-22cc-33dd-444444eeeeee"
    ///  ],
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct VectorizeMutationUuid(::std::string::String);

    impl ::std::ops::Deref for VectorizeMutationUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeMutationUuid> for ::std::string::String {
        fn from(value: VectorizeMutationUuid) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for VectorizeMutationUuid {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeMutationUuid {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeMutationUuid {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeMutationUuid {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for VectorizeMutationUuid {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::vectorize::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl VectorizeResultInfo {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for page: {e}"));
                self
            }
            pub fn per_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.per_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for per_page: {e}"));
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeResultInfo> for super::VectorizeResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeResultInfo> for VectorizeResultInfo {
            fn from(value: super::VectorizeResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct VectorizeUpdateIndexRequest {
            description:
                ::std::result::Result<super::VectorizeIndexDescription, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeUpdateIndexRequest {
            fn default() -> Self {
                Self {
                    description: Err("no value supplied for description".to_string()),
                }
            }
        }

        impl VectorizeUpdateIndexRequest {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeIndexDescription>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeUpdateIndexRequest> for super::VectorizeUpdateIndexRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeUpdateIndexRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                })
            }
        }

        impl ::std::convert::From<super::VectorizeUpdateIndexRequest> for VectorizeUpdateIndexRequest {
            fn from(value: super::VectorizeUpdateIndexRequest) -> Self {
                Self {
                    description: Ok(value.description),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum VectorizeUpsertVectorUnparsableBehavior {
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "discard")]
        Discard,
    }

    impl ::std::fmt::Display for VectorizeUpsertVectorUnparsableBehavior {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Error => f.write_str("error"),
                Self::Discard => f.write_str("discard"),
            }
        }
    }

    impl ::std::str::FromStr for VectorizeUpsertVectorUnparsableBehavior {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            match value {
                "error" => Ok(Self::Error),
                "discard" => Ok(Self::Discard),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeUpsertVectorUnparsableBehavior {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeUpsertVectorUnparsableBehavior {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeUpsertVectorUnparsableBehavior {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Identifier for a Vector
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier for a Vector",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "some-vector-id-023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct VectorizeVectorIdentifier(::std::string::String);

    impl ::std::ops::Deref for VectorizeVectorIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<VectorizeVectorIdentifier> for ::std::string::String {
        fn from(value: VectorizeVectorIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for VectorizeVectorIdentifier {
        type Err = crate::vectorize::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for VectorizeVectorIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for VectorizeVectorIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for VectorizeVectorIdentifier {
        type Error = crate::vectorize::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::vectorize::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for VectorizeVectorIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::vectorize::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct VectorizeVectorListItem {
            id: ::std::result::Result<super::VectorizeVectorIdentifier, ::std::string::String>,
        }

        impl ::std::default::Default for VectorizeVectorListItem {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl VectorizeVectorListItem {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VectorizeVectorIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<VectorizeVectorListItem> for super::VectorizeVectorListItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VectorizeVectorListItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::VectorizeVectorListItem> for VectorizeVectorListItem {
            fn from(value: super::VectorizeVectorListItem) -> Self {
                Self { id: Ok(value.id) }
            }
        }
