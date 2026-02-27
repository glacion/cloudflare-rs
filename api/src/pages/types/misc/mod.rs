use crate::pages::types::*;

        #[derive(Clone, Debug)]
        pub struct PagesApiResponseCollection {
            errors: ::std::result::Result<super::PagesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::PagesMessages, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::PagesApiResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for PagesApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl PagesApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesApiResponseCollectionResultInfo>,
                >,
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

        impl ::std::convert::TryFrom<PagesApiResponseCollection> for super::PagesApiResponseCollection {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PagesApiResponseCollection> for PagesApiResponseCollection {
            fn from(value: super::PagesApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesApiResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for PagesApiResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl PagesApiResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<PagesApiResponseCollectionResultInfo>
            for super::PagesApiResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesApiResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::PagesApiResponseCollectionResultInfo>
            for PagesApiResponseCollectionResultInfo
        {
            fn from(value: super::PagesApiResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesApiResponseCommon {
            errors: ::std::result::Result<super::PagesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::PagesMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for PagesApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl PagesApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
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

        impl ::std::convert::TryFrom<PagesApiResponseCommon> for super::PagesApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PagesApiResponseCommon> for PagesApiResponseCommon {
            fn from(value: super::PagesApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::PagesApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::PagesMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for PagesApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl PagesApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::PagesApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::PagesMessages>,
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

        impl ::std::convert::TryFrom<PagesApiResponseCommonFailure>
            for super::PagesApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PagesApiResponseCommonFailure> for PagesApiResponseCommonFailure {
            fn from(value: super::PagesApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::PagesApiResponseCommonFailureErrorsItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl PagesApiResponseCommonFailureErrorsItem {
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
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesApiResponseCommonFailureErrorsItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesApiResponseCommonFailureErrorsItem>
            for super::PagesApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::PagesApiResponseCommonFailureErrorsItem>
            for PagesApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::PagesApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl PagesApiResponseCommonFailureErrorsItemSource {
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesApiResponseCommonFailureErrorsItemSource>
            for super::PagesApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::PagesApiResponseCommonFailureErrorsItemSource>
            for PagesApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::PagesApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesBuildConfig {
            build_caching:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            build_command: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            destination_dir: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            root_dir: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            web_analytics_tag: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            web_analytics_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesBuildConfig {
            fn default() -> Self {
                Self {
                    build_caching: Ok(Default::default()),
                    build_command: Ok(Default::default()),
                    destination_dir: Ok(Default::default()),
                    root_dir: Ok(Default::default()),
                    web_analytics_tag: Err("no value supplied for web_analytics_tag".to_string()),
                    web_analytics_token: Err(
                        "no value supplied for web_analytics_token".to_string()
                    ),
                }
            }
        }

        impl PagesBuildConfig {
            pub fn build_caching<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_caching = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_caching: {e}"));
                self
            }
            pub fn build_command<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_command = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_command: {e}"));
                self
            }
            pub fn destination_dir<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.destination_dir = value.try_into().map_err(|e| {
                    format!("error converting supplied value for destination_dir: {e}")
                });
                self
            }
            pub fn root_dir<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.root_dir = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for root_dir: {e}"));
                self
            }
            pub fn web_analytics_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.web_analytics_tag = value.try_into().map_err(|e| {
                    format!("error converting supplied value for web_analytics_tag: {e}")
                });
                self
            }
            pub fn web_analytics_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.web_analytics_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for web_analytics_token: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesBuildConfig> for super::PagesBuildConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesBuildConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    build_caching: value.build_caching?,
                    build_command: value.build_command?,
                    destination_dir: value.destination_dir?,
                    root_dir: value.root_dir?,
                    web_analytics_tag: value.web_analytics_tag?,
                    web_analytics_token: value.web_analytics_token?,
                })
            }
        }

        impl ::std::convert::From<super::PagesBuildConfig> for PagesBuildConfig {
            fn from(value: super::PagesBuildConfig) -> Self {
                Self {
                    build_caching: Ok(value.build_caching),
                    build_command: Ok(value.build_command),
                    destination_dir: Ok(value.destination_dir),
                    root_dir: Ok(value.root_dir),
                    web_analytics_tag: Ok(value.web_analytics_tag),
                    web_analytics_token: Ok(value.web_analytics_token),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeployment {
            aliases: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            build_config: ::std::result::Result<super::PagesBuildConfig, ::std::string::String>,
            created_on: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            deployment_trigger: ::std::result::Result<
                super::PagesDeploymentDeploymentTrigger,
                ::std::string::String,
            >,
            env_vars: ::std::result::Result<super::PagesEnvVars, ::std::string::String>,
            environment:
                ::std::result::Result<super::PagesDeploymentEnvironment, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            is_skipped: ::std::result::Result<bool, ::std::string::String>,
            latest_stage: ::std::result::Result<super::PagesStage, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            project_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            project_name: ::std::result::Result<super::PagesProjectName, ::std::string::String>,
            short_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<super::PagesSource, ::std::string::String>,
            stages:
                ::std::result::Result<::std::vec::Vec<super::PagesStage>, ::std::string::String>,
            url: ::std::result::Result<::std::string::String, ::std::string::String>,
            uses_functions:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeployment {
            fn default() -> Self {
                Self {
                    aliases: Err("no value supplied for aliases".to_string()),
                    build_config: Err("no value supplied for build_config".to_string()),
                    created_on: Err("no value supplied for created_on".to_string()),
                    deployment_trigger: Err("no value supplied for deployment_trigger".to_string()),
                    env_vars: Err("no value supplied for env_vars".to_string()),
                    environment: Err("no value supplied for environment".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    is_skipped: Err("no value supplied for is_skipped".to_string()),
                    latest_stage: Err("no value supplied for latest_stage".to_string()),
                    modified_on: Err("no value supplied for modified_on".to_string()),
                    project_id: Err("no value supplied for project_id".to_string()),
                    project_name: Err("no value supplied for project_name".to_string()),
                    short_id: Err("no value supplied for short_id".to_string()),
                    source: Err("no value supplied for source".to_string()),
                    stages: Err("no value supplied for stages".to_string()),
                    url: Err("no value supplied for url".to_string()),
                    uses_functions: Ok(Default::default()),
                }
            }
        }

        impl PagesDeployment {
            pub fn aliases<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.aliases = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for aliases: {e}"));
                self
            }
            pub fn build_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesBuildConfig>,
                T::Error: ::std::fmt::Display,
            {
                self.build_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_config: {e}"));
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn deployment_trigger<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeploymentDeploymentTrigger>,
                T::Error: ::std::fmt::Display,
            {
                self.deployment_trigger = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deployment_trigger: {e}")
                });
                self
            }
            pub fn env_vars<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesEnvVars>,
                T::Error: ::std::fmt::Display,
            {
                self.env_vars = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for env_vars: {e}"));
                self
            }
            pub fn environment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeploymentEnvironment>,
                T::Error: ::std::fmt::Display,
            {
                self.environment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for environment: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_skipped<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.is_skipped = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for is_skipped: {e}"));
                self
            }
            pub fn latest_stage<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesStage>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_stage = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for latest_stage: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for project_id: {e}"));
                self
            }
            pub fn project_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesProjectName>,
                T::Error: ::std::fmt::Display,
            {
                self.project_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for project_name: {e}"));
                self
            }
            pub fn short_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.short_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for short_id: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesSource>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
            pub fn stages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PagesStage>>,
                T::Error: ::std::fmt::Display,
            {
                self.stages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for stages: {e}"));
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
            pub fn uses_functions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.uses_functions = value.try_into().map_err(|e| {
                    format!("error converting supplied value for uses_functions: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeployment> for super::PagesDeployment {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeployment,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    aliases: value.aliases?,
                    build_config: value.build_config?,
                    created_on: value.created_on?,
                    deployment_trigger: value.deployment_trigger?,
                    env_vars: value.env_vars?,
                    environment: value.environment?,
                    id: value.id?,
                    is_skipped: value.is_skipped?,
                    latest_stage: value.latest_stage?,
                    modified_on: value.modified_on?,
                    project_id: value.project_id?,
                    project_name: value.project_name?,
                    short_id: value.short_id?,
                    source: value.source?,
                    stages: value.stages?,
                    url: value.url?,
                    uses_functions: value.uses_functions?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeployment> for PagesDeployment {
            fn from(value: super::PagesDeployment) -> Self {
                Self {
                    aliases: Ok(value.aliases),
                    build_config: Ok(value.build_config),
                    created_on: Ok(value.created_on),
                    deployment_trigger: Ok(value.deployment_trigger),
                    env_vars: Ok(value.env_vars),
                    environment: Ok(value.environment),
                    id: Ok(value.id),
                    is_skipped: Ok(value.is_skipped),
                    latest_stage: Ok(value.latest_stage),
                    modified_on: Ok(value.modified_on),
                    project_id: Ok(value.project_id),
                    project_name: Ok(value.project_name),
                    short_id: Ok(value.short_id),
                    source: Ok(value.source),
                    stages: Ok(value.stages),
                    url: Ok(value.url),
                    uses_functions: Ok(value.uses_functions),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValues {
            ai_bindings: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesAiBindingsValue,
                >,
                ::std::string::String,
            >,
            always_use_latest_compatibility_date:
                ::std::result::Result<bool, ::std::string::String>,
            analytics_engine_datasets: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue,
                >,
                ::std::string::String,
            >,
            browsers: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                ::std::string::String,
            >,
            build_image_major_version: ::std::result::Result<i64, ::std::string::String>,
            compatibility_date: ::std::result::Result<::std::string::String, ::std::string::String>,
            compatibility_flags: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            d1_databases: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesD1DatabasesValue,
                >,
                ::std::string::String,
            >,
            durable_object_namespaces: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesDurableObjectNamespacesValue,
                >,
                ::std::string::String,
            >,
            env_vars: ::std::result::Result<super::PagesEnvVars, ::std::string::String>,
            fail_open: ::std::result::Result<bool, ::std::string::String>,
            hyperdrive_bindings: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesHyperdriveBindingsValue,
                >,
                ::std::string::String,
            >,
            kv_namespaces: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesKvNamespacesValue,
                >,
                ::std::string::String,
            >,
            limits: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesLimits>,
                ::std::string::String,
            >,
            mtls_certificates: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesMtlsCertificatesValue,
                >,
                ::std::string::String,
            >,
            placement: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesPlacement>,
                ::std::string::String,
            >,
            queue_producers: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesQueueProducersValue,
                >,
                ::std::string::String,
            >,
            r2_buckets: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesR2BucketsValue,
                >,
                ::std::string::String,
            >,
            services: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesServicesValue,
                >,
                ::std::string::String,
            >,
            usage_model: ::std::result::Result<
                super::PagesDeploymentConfigValuesUsageModel,
                ::std::string::String,
            >,
            vectorize_bindings: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::PagesDeploymentConfigValuesVectorizeBindingsValue,
                >,
                ::std::string::String,
            >,
            wrangler_config_hash: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesDeploymentConfigValues {
            fn default() -> Self {
                Self {
                    ai_bindings: Ok(Default::default()),
                    always_use_latest_compatibility_date: Err(
                        "no value supplied for always_use_latest_compatibility_date".to_string(),
                    ),
                    analytics_engine_datasets: Ok(Default::default()),
                    browsers: Ok(Default::default()),
                    build_image_major_version: Err(
                        "no value supplied for build_image_major_version".to_string(),
                    ),
                    compatibility_date: Err("no value supplied for compatibility_date".to_string()),
                    compatibility_flags: Err(
                        "no value supplied for compatibility_flags".to_string()
                    ),
                    d1_databases: Ok(Default::default()),
                    durable_object_namespaces: Ok(Default::default()),
                    env_vars: Err("no value supplied for env_vars".to_string()),
                    fail_open: Err("no value supplied for fail_open".to_string()),
                    hyperdrive_bindings: Ok(Default::default()),
                    kv_namespaces: Ok(Default::default()),
                    limits: Ok(Default::default()),
                    mtls_certificates: Ok(Default::default()),
                    placement: Ok(Default::default()),
                    queue_producers: Ok(Default::default()),
                    r2_buckets: Ok(Default::default()),
                    services: Ok(Default::default()),
                    usage_model: Err("no value supplied for usage_model".to_string()),
                    vectorize_bindings: Ok(Default::default()),
                    wrangler_config_hash: Ok(Default::default()),
                }
            }
        }

        impl PagesDeploymentConfigValues {
            pub fn ai_bindings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesAiBindingsValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ai_bindings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ai_bindings: {e}"));
                self
            }
            pub fn always_use_latest_compatibility_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self . always_use_latest_compatibility_date = value . try_into () . map_err (| e | format ! ("error converting supplied value for always_use_latest_compatibility_date: {e}")) ;
                self
            }
            pub fn analytics_engine_datasets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.analytics_engine_datasets = value.try_into().map_err(|e| {
                    format!("error converting supplied value for analytics_engine_datasets: {e}")
                });
                self
            }
            pub fn browsers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.browsers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for browsers: {e}"));
                self
            }
            pub fn build_image_major_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.build_image_major_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for build_image_major_version: {e}")
                });
                self
            }
            pub fn compatibility_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.compatibility_date = value.try_into().map_err(|e| {
                    format!("error converting supplied value for compatibility_date: {e}")
                });
                self
            }
            pub fn compatibility_flags<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.compatibility_flags = value.try_into().map_err(|e| {
                    format!("error converting supplied value for compatibility_flags: {e}")
                });
                self
            }
            pub fn d1_databases<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesD1DatabasesValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.d1_databases = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for d1_databases: {e}"));
                self
            }
            pub fn durable_object_namespaces<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesDurableObjectNamespacesValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.durable_object_namespaces = value.try_into().map_err(|e| {
                    format!("error converting supplied value for durable_object_namespaces: {e}")
                });
                self
            }
            pub fn env_vars<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesEnvVars>,
                T::Error: ::std::fmt::Display,
            {
                self.env_vars = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for env_vars: {e}"));
                self
            }
            pub fn fail_open<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.fail_open = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fail_open: {e}"));
                self
            }
            pub fn hyperdrive_bindings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesHyperdriveBindingsValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.hyperdrive_bindings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for hyperdrive_bindings: {e}")
                });
                self
            }
            pub fn kv_namespaces<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesKvNamespacesValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.kv_namespaces = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kv_namespaces: {e}"));
                self
            }
            pub fn limits<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesLimits>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.limits = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for limits: {e}"));
                self
            }
            pub fn mtls_certificates<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesMtlsCertificatesValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mtls_certificates = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mtls_certificates: {e}")
                });
                self
            }
            pub fn placement<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesPlacement>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.placement = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for placement: {e}"));
                self
            }
            pub fn queue_producers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesQueueProducersValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.queue_producers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for queue_producers: {e}")
                });
                self
            }
            pub fn r2_buckets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesR2BucketsValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.r2_buckets = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for r2_buckets: {e}"));
                self
            }
            pub fn services<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesServicesValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.services = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for services: {e}"));
                self
            }
            pub fn usage_model<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeploymentConfigValuesUsageModel>,
                T::Error: ::std::fmt::Display,
            {
                self.usage_model = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for usage_model: {e}"));
                self
            }
            pub fn vectorize_bindings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PagesDeploymentConfigValuesVectorizeBindingsValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.vectorize_bindings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for vectorize_bindings: {e}")
                });
                self
            }
            pub fn wrangler_config_hash<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.wrangler_config_hash = value.try_into().map_err(|e| {
                    format!("error converting supplied value for wrangler_config_hash: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValues> for super::PagesDeploymentConfigValues {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValues,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ai_bindings: value.ai_bindings?,
                    always_use_latest_compatibility_date: value
                        .always_use_latest_compatibility_date?,
                    analytics_engine_datasets: value.analytics_engine_datasets?,
                    browsers: value.browsers?,
                    build_image_major_version: value.build_image_major_version?,
                    compatibility_date: value.compatibility_date?,
                    compatibility_flags: value.compatibility_flags?,
                    d1_databases: value.d1_databases?,
                    durable_object_namespaces: value.durable_object_namespaces?,
                    env_vars: value.env_vars?,
                    fail_open: value.fail_open?,
                    hyperdrive_bindings: value.hyperdrive_bindings?,
                    kv_namespaces: value.kv_namespaces?,
                    limits: value.limits?,
                    mtls_certificates: value.mtls_certificates?,
                    placement: value.placement?,
                    queue_producers: value.queue_producers?,
                    r2_buckets: value.r2_buckets?,
                    services: value.services?,
                    usage_model: value.usage_model?,
                    vectorize_bindings: value.vectorize_bindings?,
                    wrangler_config_hash: value.wrangler_config_hash?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValues> for PagesDeploymentConfigValues {
            fn from(value: super::PagesDeploymentConfigValues) -> Self {
                Self {
                    ai_bindings: Ok(value.ai_bindings),
                    always_use_latest_compatibility_date: Ok(
                        value.always_use_latest_compatibility_date
                    ),
                    analytics_engine_datasets: Ok(value.analytics_engine_datasets),
                    browsers: Ok(value.browsers),
                    build_image_major_version: Ok(value.build_image_major_version),
                    compatibility_date: Ok(value.compatibility_date),
                    compatibility_flags: Ok(value.compatibility_flags),
                    d1_databases: Ok(value.d1_databases),
                    durable_object_namespaces: Ok(value.durable_object_namespaces),
                    env_vars: Ok(value.env_vars),
                    fail_open: Ok(value.fail_open),
                    hyperdrive_bindings: Ok(value.hyperdrive_bindings),
                    kv_namespaces: Ok(value.kv_namespaces),
                    limits: Ok(value.limits),
                    mtls_certificates: Ok(value.mtls_certificates),
                    placement: Ok(value.placement),
                    queue_producers: Ok(value.queue_producers),
                    r2_buckets: Ok(value.r2_buckets),
                    services: Ok(value.services),
                    usage_model: Ok(value.usage_model),
                    vectorize_bindings: Ok(value.vectorize_bindings),
                    wrangler_config_hash: Ok(value.wrangler_config_hash),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesAiBindingsValue {
            project_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesAiBindingsValue {
            fn default() -> Self {
                Self {
                    project_id: Err("no value supplied for project_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesAiBindingsValue {
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for project_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesAiBindingsValue>
            for super::PagesDeploymentConfigValuesAiBindingsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesAiBindingsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    project_id: value.project_id?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesAiBindingsValue>
            for PagesDeploymentConfigValuesAiBindingsValue
        {
            fn from(value: super::PagesDeploymentConfigValuesAiBindingsValue) -> Self {
                Self {
                    project_id: Ok(value.project_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue {
            dataset: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue {
            fn default() -> Self {
                Self {
                    dataset: Err("no value supplied for dataset".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue {
            pub fn dataset<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.dataset = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dataset: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue>
            for super::PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dataset: value.dataset?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue>
            for PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue
        {
            fn from(value: super::PagesDeploymentConfigValuesAnalyticsEngineDatasetsValue) -> Self {
                Self {
                    dataset: Ok(value.dataset),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesD1DatabasesValue {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesD1DatabasesValue {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesD1DatabasesValue {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesD1DatabasesValue>
            for super::PagesDeploymentConfigValuesD1DatabasesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesD1DatabasesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesD1DatabasesValue>
            for PagesDeploymentConfigValuesD1DatabasesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesD1DatabasesValue) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesDurableObjectNamespacesValue {
            namespace_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesDurableObjectNamespacesValue {
            fn default() -> Self {
                Self {
                    namespace_id: Err("no value supplied for namespace_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesDurableObjectNamespacesValue {
            pub fn namespace_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesDurableObjectNamespacesValue>
            for super::PagesDeploymentConfigValuesDurableObjectNamespacesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesDurableObjectNamespacesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    namespace_id: value.namespace_id?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesDurableObjectNamespacesValue>
            for PagesDeploymentConfigValuesDurableObjectNamespacesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesDurableObjectNamespacesValue) -> Self {
                Self {
                    namespace_id: Ok(value.namespace_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesHyperdriveBindingsValue {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesHyperdriveBindingsValue {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesHyperdriveBindingsValue {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesHyperdriveBindingsValue>
            for super::PagesDeploymentConfigValuesHyperdriveBindingsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesHyperdriveBindingsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesHyperdriveBindingsValue>
            for PagesDeploymentConfigValuesHyperdriveBindingsValue
        {
            fn from(value: super::PagesDeploymentConfigValuesHyperdriveBindingsValue) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesKvNamespacesValue {
            namespace_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesKvNamespacesValue {
            fn default() -> Self {
                Self {
                    namespace_id: Err("no value supplied for namespace_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesKvNamespacesValue {
            pub fn namespace_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesKvNamespacesValue>
            for super::PagesDeploymentConfigValuesKvNamespacesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesKvNamespacesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    namespace_id: value.namespace_id?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesKvNamespacesValue>
            for PagesDeploymentConfigValuesKvNamespacesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesKvNamespacesValue) -> Self {
                Self {
                    namespace_id: Ok(value.namespace_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesLimits {
            cpu_ms: ::std::result::Result<i64, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesLimits {
            fn default() -> Self {
                Self {
                    cpu_ms: Err("no value supplied for cpu_ms".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesLimits {
            pub fn cpu_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_ms = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cpu_ms: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesLimits>
            for super::PagesDeploymentConfigValuesLimits
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesLimits,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cpu_ms: value.cpu_ms?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesLimits>
            for PagesDeploymentConfigValuesLimits
        {
            fn from(value: super::PagesDeploymentConfigValuesLimits) -> Self {
                Self {
                    cpu_ms: Ok(value.cpu_ms),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesMtlsCertificatesValue {
            certificate_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesMtlsCertificatesValue {
            fn default() -> Self {
                Self {
                    certificate_id: Err("no value supplied for certificate_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesMtlsCertificatesValue {
            pub fn certificate_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.certificate_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for certificate_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesMtlsCertificatesValue>
            for super::PagesDeploymentConfigValuesMtlsCertificatesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesMtlsCertificatesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    certificate_id: value.certificate_id?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesMtlsCertificatesValue>
            for PagesDeploymentConfigValuesMtlsCertificatesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesMtlsCertificatesValue) -> Self {
                Self {
                    certificate_id: Ok(value.certificate_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesPlacement {
            mode: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesPlacement {
            fn default() -> Self {
                Self {
                    mode: Err("no value supplied for mode".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesPlacement {
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesPlacement>
            for super::PagesDeploymentConfigValuesPlacement
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesPlacement,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { mode: value.mode? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesPlacement>
            for PagesDeploymentConfigValuesPlacement
        {
            fn from(value: super::PagesDeploymentConfigValuesPlacement) -> Self {
                Self {
                    mode: Ok(value.mode),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesQueueProducersValue {
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesQueueProducersValue {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesQueueProducersValue {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesQueueProducersValue>
            for super::PagesDeploymentConfigValuesQueueProducersValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesQueueProducersValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { name: value.name? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesQueueProducersValue>
            for PagesDeploymentConfigValuesQueueProducersValue
        {
            fn from(value: super::PagesDeploymentConfigValuesQueueProducersValue) -> Self {
                Self {
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesR2BucketsValue {
            jurisdiction: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesR2BucketsValue {
            fn default() -> Self {
                Self {
                    jurisdiction: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesR2BucketsValue {
            pub fn jurisdiction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.jurisdiction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for jurisdiction: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesR2BucketsValue>
            for super::PagesDeploymentConfigValuesR2BucketsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesR2BucketsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    jurisdiction: value.jurisdiction?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesR2BucketsValue>
            for PagesDeploymentConfigValuesR2BucketsValue
        {
            fn from(value: super::PagesDeploymentConfigValuesR2BucketsValue) -> Self {
                Self {
                    jurisdiction: Ok(value.jurisdiction),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequest {
            ai_bindings: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequestAiBindingsValue>,
                >,
                ::std::string::String,
            >,
            always_use_latest_compatibility_date:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            analytics_engine_datasets: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue,
                    >,
                >,
                ::std::string::String,
            >,
            browsers: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                ::std::string::String,
            >,
            build_image_major_version:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            compatibility_date: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            compatibility_flags: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            d1_databases: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestD1DatabasesValue,
                    >,
                >,
                ::std::string::String,
            >,
            durable_object_namespaces: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue,
                    >,
                >,
                ::std::string::String,
            >,
            env_vars: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequestEnvVarsValue>,
                >,
                ::std::string::String,
            >,
            fail_open: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            hyperdrive_bindings: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestHyperdriveBindingsValue,
                    >,
                >,
                ::std::string::String,
            >,
            kv_namespaces: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestKvNamespacesValue,
                    >,
                >,
                ::std::string::String,
            >,
            limits: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesRequestLimits>,
                ::std::string::String,
            >,
            mtls_certificates: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestMtlsCertificatesValue,
                    >,
                >,
                ::std::string::String,
            >,
            placement: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesRequestPlacement>,
                ::std::string::String,
            >,
            queue_producers: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestQueueProducersValue,
                    >,
                >,
                ::std::string::String,
            >,
            r2_buckets: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequestR2BucketsValue>,
                >,
                ::std::string::String,
            >,
            services: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequestServicesValue>,
                >,
                ::std::string::String,
            >,
            usage_model: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesRequestUsageModel>,
                ::std::string::String,
            >,
            vectorize_bindings: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::std::option::Option<
                        super::PagesDeploymentConfigValuesRequestVectorizeBindingsValue,
                    >,
                >,
                ::std::string::String,
            >,
            wrangler_config_hash: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequest {
            fn default() -> Self {
                Self {
                    ai_bindings: Ok(Default::default()),
                    always_use_latest_compatibility_date: Ok(Default::default()),
                    analytics_engine_datasets: Ok(Default::default()),
                    browsers: Ok(Default::default()),
                    build_image_major_version: Ok(Default::default()),
                    compatibility_date: Ok(Default::default()),
                    compatibility_flags: Ok(Default::default()),
                    d1_databases: Ok(Default::default()),
                    durable_object_namespaces: Ok(Default::default()),
                    env_vars: Ok(Default::default()),
                    fail_open: Ok(Default::default()),
                    hyperdrive_bindings: Ok(Default::default()),
                    kv_namespaces: Ok(Default::default()),
                    limits: Ok(Default::default()),
                    mtls_certificates: Ok(Default::default()),
                    placement: Ok(Default::default()),
                    queue_producers: Ok(Default::default()),
                    r2_buckets: Ok(Default::default()),
                    services: Ok(Default::default()),
                    usage_model: Ok(Default::default()),
                    vectorize_bindings: Ok(Default::default()),
                    wrangler_config_hash: Ok(Default::default()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequest {
            pub fn ai_bindings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestAiBindingsValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ai_bindings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ai_bindings: {e}"));
                self
            }
            pub fn always_use_latest_compatibility_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self . always_use_latest_compatibility_date = value . try_into () . map_err (| e | format ! ("error converting supplied value for always_use_latest_compatibility_date: {e}")) ;
                self
            }
            pub fn analytics_engine_datasets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.analytics_engine_datasets = value.try_into().map_err(|e| {
                    format!("error converting supplied value for analytics_engine_datasets: {e}")
                });
                self
            }
            pub fn browsers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.browsers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for browsers: {e}"));
                self
            }
            pub fn build_image_major_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_image_major_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for build_image_major_version: {e}")
                });
                self
            }
            pub fn compatibility_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.compatibility_date = value.try_into().map_err(|e| {
                    format!("error converting supplied value for compatibility_date: {e}")
                });
                self
            }
            pub fn compatibility_flags<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.compatibility_flags = value.try_into().map_err(|e| {
                    format!("error converting supplied value for compatibility_flags: {e}")
                });
                self
            }
            pub fn d1_databases<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestD1DatabasesValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.d1_databases = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for d1_databases: {e}"));
                self
            }
            pub fn durable_object_namespaces<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.durable_object_namespaces = value.try_into().map_err(|e| {
                    format!("error converting supplied value for durable_object_namespaces: {e}")
                });
                self
            }
            pub fn env_vars<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestEnvVarsValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.env_vars = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for env_vars: {e}"));
                self
            }
            pub fn fail_open<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.fail_open = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fail_open: {e}"));
                self
            }
            pub fn hyperdrive_bindings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestHyperdriveBindingsValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.hyperdrive_bindings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for hyperdrive_bindings: {e}")
                });
                self
            }
            pub fn kv_namespaces<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestKvNamespacesValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.kv_namespaces = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kv_namespaces: {e}"));
                self
            }
            pub fn limits<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequestLimits>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.limits = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for limits: {e}"));
                self
            }
            pub fn mtls_certificates<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestMtlsCertificatesValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mtls_certificates = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mtls_certificates: {e}")
                });
                self
            }
            pub fn placement<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequestPlacement>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.placement = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for placement: {e}"));
                self
            }
            pub fn queue_producers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestQueueProducersValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.queue_producers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for queue_producers: {e}")
                });
                self
            }
            pub fn r2_buckets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestR2BucketsValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.r2_buckets = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for r2_buckets: {e}"));
                self
            }
            pub fn services<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestServicesValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.services = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for services: {e}"));
                self
            }
            pub fn usage_model<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequestUsageModel>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.usage_model = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for usage_model: {e}"));
                self
            }
            pub fn vectorize_bindings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::option::Option<
                            super::PagesDeploymentConfigValuesRequestVectorizeBindingsValue,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.vectorize_bindings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for vectorize_bindings: {e}")
                });
                self
            }
            pub fn wrangler_config_hash<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.wrangler_config_hash = value.try_into().map_err(|e| {
                    format!("error converting supplied value for wrangler_config_hash: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequest>
            for super::PagesDeploymentConfigValuesRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ai_bindings: value.ai_bindings?,
                    always_use_latest_compatibility_date: value
                        .always_use_latest_compatibility_date?,
                    analytics_engine_datasets: value.analytics_engine_datasets?,
                    browsers: value.browsers?,
                    build_image_major_version: value.build_image_major_version?,
                    compatibility_date: value.compatibility_date?,
                    compatibility_flags: value.compatibility_flags?,
                    d1_databases: value.d1_databases?,
                    durable_object_namespaces: value.durable_object_namespaces?,
                    env_vars: value.env_vars?,
                    fail_open: value.fail_open?,
                    hyperdrive_bindings: value.hyperdrive_bindings?,
                    kv_namespaces: value.kv_namespaces?,
                    limits: value.limits?,
                    mtls_certificates: value.mtls_certificates?,
                    placement: value.placement?,
                    queue_producers: value.queue_producers?,
                    r2_buckets: value.r2_buckets?,
                    services: value.services?,
                    usage_model: value.usage_model?,
                    vectorize_bindings: value.vectorize_bindings?,
                    wrangler_config_hash: value.wrangler_config_hash?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequest>
            for PagesDeploymentConfigValuesRequest
        {
            fn from(value: super::PagesDeploymentConfigValuesRequest) -> Self {
                Self {
                    ai_bindings: Ok(value.ai_bindings),
                    always_use_latest_compatibility_date: Ok(
                        value.always_use_latest_compatibility_date
                    ),
                    analytics_engine_datasets: Ok(value.analytics_engine_datasets),
                    browsers: Ok(value.browsers),
                    build_image_major_version: Ok(value.build_image_major_version),
                    compatibility_date: Ok(value.compatibility_date),
                    compatibility_flags: Ok(value.compatibility_flags),
                    d1_databases: Ok(value.d1_databases),
                    durable_object_namespaces: Ok(value.durable_object_namespaces),
                    env_vars: Ok(value.env_vars),
                    fail_open: Ok(value.fail_open),
                    hyperdrive_bindings: Ok(value.hyperdrive_bindings),
                    kv_namespaces: Ok(value.kv_namespaces),
                    limits: Ok(value.limits),
                    mtls_certificates: Ok(value.mtls_certificates),
                    placement: Ok(value.placement),
                    queue_producers: Ok(value.queue_producers),
                    r2_buckets: Ok(value.r2_buckets),
                    services: Ok(value.services),
                    usage_model: Ok(value.usage_model),
                    vectorize_bindings: Ok(value.vectorize_bindings),
                    wrangler_config_hash: Ok(value.wrangler_config_hash),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestAiBindingsValue {
            project_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestAiBindingsValue {
            fn default() -> Self {
                Self {
                    project_id: Err("no value supplied for project_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestAiBindingsValue {
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for project_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestAiBindingsValue>
            for super::PagesDeploymentConfigValuesRequestAiBindingsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestAiBindingsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    project_id: value.project_id?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestAiBindingsValue>
            for PagesDeploymentConfigValuesRequestAiBindingsValue
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestAiBindingsValue) -> Self {
                Self {
                    project_id: Ok(value.project_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue {
            dataset: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue {
            fn default() -> Self {
                Self {
                    dataset: Err("no value supplied for dataset".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue {
            pub fn dataset<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.dataset = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dataset: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue>
            for super::PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestAnalyticsEngineDatasetsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dataset: value.dataset?,
                })
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestD1DatabasesValue {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestD1DatabasesValue {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestD1DatabasesValue {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestD1DatabasesValue>
            for super::PagesDeploymentConfigValuesRequestD1DatabasesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestD1DatabasesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestD1DatabasesValue>
            for PagesDeploymentConfigValuesRequestD1DatabasesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestD1DatabasesValue) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue {
            namespace_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue {
            fn default() -> Self {
                Self {
                    namespace_id: Err("no value supplied for namespace_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue {
            pub fn namespace_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue>
            for super::PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestDurableObjectNamespacesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    namespace_id: value.namespace_id?,
                })
            }
        }

    ///`PagesDeploymentConfigValuesRequestEnvVarsValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/pages_plain_text_env_var"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/pages_secret_text_env_var"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum PagesDeploymentConfigValuesRequestEnvVarsValue {
        PlainTextEnvVar(PagesPlainTextEnvVar),
        SecretTextEnvVar(PagesSecretTextEnvVar),
    }

    impl ::std::convert::From<PagesPlainTextEnvVar> for PagesDeploymentConfigValuesRequestEnvVarsValue {
        fn from(value: PagesPlainTextEnvVar) -> Self {
            Self::PlainTextEnvVar(value)
        }
    }

    impl ::std::convert::From<PagesSecretTextEnvVar>
        for PagesDeploymentConfigValuesRequestEnvVarsValue
    {
        fn from(value: PagesSecretTextEnvVar) -> Self {
            Self::SecretTextEnvVar(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestHyperdriveBindingsValue {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestHyperdriveBindingsValue {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestHyperdriveBindingsValue {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestHyperdriveBindingsValue>
            for super::PagesDeploymentConfigValuesRequestHyperdriveBindingsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestHyperdriveBindingsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestHyperdriveBindingsValue>
            for PagesDeploymentConfigValuesRequestHyperdriveBindingsValue
        {
            fn from(
                value: super::PagesDeploymentConfigValuesRequestHyperdriveBindingsValue,
            ) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestKvNamespacesValue {
            namespace_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestKvNamespacesValue {
            fn default() -> Self {
                Self {
                    namespace_id: Err("no value supplied for namespace_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestKvNamespacesValue {
            pub fn namespace_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.namespace_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for namespace_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestKvNamespacesValue>
            for super::PagesDeploymentConfigValuesRequestKvNamespacesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestKvNamespacesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    namespace_id: value.namespace_id?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestKvNamespacesValue>
            for PagesDeploymentConfigValuesRequestKvNamespacesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestKvNamespacesValue) -> Self {
                Self {
                    namespace_id: Ok(value.namespace_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestLimits {
            cpu_ms: ::std::result::Result<i64, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestLimits {
            fn default() -> Self {
                Self {
                    cpu_ms: Err("no value supplied for cpu_ms".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestLimits {
            pub fn cpu_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_ms = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cpu_ms: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestLimits>
            for super::PagesDeploymentConfigValuesRequestLimits
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestLimits,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cpu_ms: value.cpu_ms?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestLimits>
            for PagesDeploymentConfigValuesRequestLimits
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestLimits) -> Self {
                Self {
                    cpu_ms: Ok(value.cpu_ms),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestMtlsCertificatesValue {
            certificate_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestMtlsCertificatesValue {
            fn default() -> Self {
                Self {
                    certificate_id: Err("no value supplied for certificate_id".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestMtlsCertificatesValue {
            pub fn certificate_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.certificate_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for certificate_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestMtlsCertificatesValue>
            for super::PagesDeploymentConfigValuesRequestMtlsCertificatesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestMtlsCertificatesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    certificate_id: value.certificate_id?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestMtlsCertificatesValue>
            for PagesDeploymentConfigValuesRequestMtlsCertificatesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestMtlsCertificatesValue) -> Self {
                Self {
                    certificate_id: Ok(value.certificate_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestPlacement {
            mode: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestPlacement {
            fn default() -> Self {
                Self {
                    mode: Err("no value supplied for mode".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestPlacement {
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestPlacement>
            for super::PagesDeploymentConfigValuesRequestPlacement
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestPlacement,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { mode: value.mode? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestPlacement>
            for PagesDeploymentConfigValuesRequestPlacement
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestPlacement) -> Self {
                Self {
                    mode: Ok(value.mode),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestQueueProducersValue {
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestQueueProducersValue {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestQueueProducersValue {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestQueueProducersValue>
            for super::PagesDeploymentConfigValuesRequestQueueProducersValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestQueueProducersValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { name: value.name? })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestQueueProducersValue>
            for PagesDeploymentConfigValuesRequestQueueProducersValue
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestQueueProducersValue) -> Self {
                Self {
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestR2BucketsValue {
            jurisdiction: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestR2BucketsValue {
            fn default() -> Self {
                Self {
                    jurisdiction: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestR2BucketsValue {
            pub fn jurisdiction<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.jurisdiction = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for jurisdiction: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestR2BucketsValue>
            for super::PagesDeploymentConfigValuesRequestR2BucketsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestR2BucketsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    jurisdiction: value.jurisdiction?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestR2BucketsValue>
            for PagesDeploymentConfigValuesRequestR2BucketsValue
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestR2BucketsValue) -> Self {
                Self {
                    jurisdiction: Ok(value.jurisdiction),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestServicesValue {
            entrypoint: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            environment: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            service: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestServicesValue {
            fn default() -> Self {
                Self {
                    entrypoint: Ok(Default::default()),
                    environment: Ok(Default::default()),
                    service: Err("no value supplied for service".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestServicesValue {
            pub fn entrypoint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.entrypoint = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for entrypoint: {e}"));
                self
            }
            pub fn environment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.environment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for environment: {e}"));
                self
            }
            pub fn service<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.service = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for service: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestServicesValue>
            for super::PagesDeploymentConfigValuesRequestServicesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestServicesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    entrypoint: value.entrypoint?,
                    environment: value.environment?,
                    service: value.service?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestServicesValue>
            for PagesDeploymentConfigValuesRequestServicesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesRequestServicesValue) -> Self {
                Self {
                    entrypoint: Ok(value.entrypoint),
                    environment: Ok(value.environment),
                    service: Ok(value.service),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesDeploymentConfigValuesRequestUsageModel {
        #[serde(rename = "standard")]
        Standard,
        #[serde(rename = "bundled")]
        Bundled,
        #[serde(rename = "unbound")]
        Unbound,
    }

    impl ::std::fmt::Display for PagesDeploymentConfigValuesRequestUsageModel {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Standard => f.write_str("standard"),
                Self::Bundled => f.write_str("bundled"),
                Self::Unbound => f.write_str("unbound"),
            }
        }
    }

    impl ::std::str::FromStr for PagesDeploymentConfigValuesRequestUsageModel {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "standard" => Ok(Self::Standard),
                "bundled" => Ok(Self::Bundled),
                "unbound" => Ok(Self::Unbound),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDeploymentConfigValuesRequestUsageModel {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesRequestVectorizeBindingsValue {
            index_name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesRequestVectorizeBindingsValue {
            fn default() -> Self {
                Self {
                    index_name: Err("no value supplied for index_name".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesRequestVectorizeBindingsValue {
            pub fn index_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.index_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for index_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesRequestVectorizeBindingsValue>
            for super::PagesDeploymentConfigValuesRequestVectorizeBindingsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesRequestVectorizeBindingsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    index_name: value.index_name?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesRequestVectorizeBindingsValue>
            for PagesDeploymentConfigValuesRequestVectorizeBindingsValue
        {
            fn from(
                value: super::PagesDeploymentConfigValuesRequestVectorizeBindingsValue,
            ) -> Self {
                Self {
                    index_name: Ok(value.index_name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesServicesValue {
            entrypoint: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            environment: ::std::result::Result<::std::string::String, ::std::string::String>,
            service: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesServicesValue {
            fn default() -> Self {
                Self {
                    entrypoint: Ok(Default::default()),
                    environment: Err("no value supplied for environment".to_string()),
                    service: Err("no value supplied for service".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesServicesValue {
            pub fn entrypoint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.entrypoint = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for entrypoint: {e}"));
                self
            }
            pub fn environment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.environment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for environment: {e}"));
                self
            }
            pub fn service<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.service = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for service: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesServicesValue>
            for super::PagesDeploymentConfigValuesServicesValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesServicesValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    entrypoint: value.entrypoint?,
                    environment: value.environment?,
                    service: value.service?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesServicesValue>
            for PagesDeploymentConfigValuesServicesValue
        {
            fn from(value: super::PagesDeploymentConfigValuesServicesValue) -> Self {
                Self {
                    entrypoint: Ok(value.entrypoint),
                    environment: Ok(value.environment),
                    service: Ok(value.service),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesDeploymentConfigValuesUsageModel {
        #[serde(rename = "standard")]
        Standard,
        #[serde(rename = "bundled")]
        Bundled,
        #[serde(rename = "unbound")]
        Unbound,
    }

    impl ::std::fmt::Display for PagesDeploymentConfigValuesUsageModel {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Standard => f.write_str("standard"),
                Self::Bundled => f.write_str("bundled"),
                Self::Unbound => f.write_str("unbound"),
            }
        }
    }

    impl ::std::str::FromStr for PagesDeploymentConfigValuesUsageModel {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "standard" => Ok(Self::Standard),
                "bundled" => Ok(Self::Bundled),
                "unbound" => Ok(Self::Unbound),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDeploymentConfigValuesUsageModel {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesDeploymentConfigValuesUsageModel {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesDeploymentConfigValuesUsageModel {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentConfigValuesVectorizeBindingsValue {
            index_name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentConfigValuesVectorizeBindingsValue {
            fn default() -> Self {
                Self {
                    index_name: Err("no value supplied for index_name".to_string()),
                }
            }
        }

        impl PagesDeploymentConfigValuesVectorizeBindingsValue {
            pub fn index_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.index_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for index_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentConfigValuesVectorizeBindingsValue>
            for super::PagesDeploymentConfigValuesVectorizeBindingsValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentConfigValuesVectorizeBindingsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    index_name: value.index_name?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentConfigValuesVectorizeBindingsValue>
            for PagesDeploymentConfigValuesVectorizeBindingsValue
        {
            fn from(value: super::PagesDeploymentConfigValuesVectorizeBindingsValue) -> Self {
                Self {
                    index_name: Ok(value.index_name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentCreateDeploymentBody {
            branch: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            commit_dirty: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentCreateDeploymentBodyCommitDirty>,
                ::std::string::String,
            >,
            commit_hash: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            commit_message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            functions_filepath_routing_config_json: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            headers: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            manifest: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pages_build_output_dir: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            redirects: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            routes_json: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            worker_bundle: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            worker_js: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            wrangler_config_hash: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesDeploymentCreateDeploymentBody {
            fn default() -> Self {
                Self {
                    branch: Ok(Default::default()),
                    commit_dirty: Ok(Default::default()),
                    commit_hash: Ok(Default::default()),
                    commit_message: Ok(Default::default()),
                    functions_filepath_routing_config_json: Ok(Default::default()),
                    headers: Ok(Default::default()),
                    manifest: Ok(Default::default()),
                    pages_build_output_dir: Ok(Default::default()),
                    redirects: Ok(Default::default()),
                    routes_json: Ok(Default::default()),
                    worker_bundle: Ok(Default::default()),
                    worker_js: Ok(Default::default()),
                    wrangler_config_hash: Ok(Default::default()),
                }
            }
        }

        impl PagesDeploymentCreateDeploymentBody {
            pub fn branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.branch = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for branch: {e}"));
                self
            }
            pub fn commit_dirty<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentCreateDeploymentBodyCommitDirty>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.commit_dirty = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for commit_dirty: {e}"));
                self
            }
            pub fn commit_hash<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.commit_hash = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for commit_hash: {e}"));
                self
            }
            pub fn commit_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.commit_message = value.try_into().map_err(|e| {
                    format!("error converting supplied value for commit_message: {e}")
                });
                self
            }
            pub fn functions_filepath_routing_config_json<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self . functions_filepath_routing_config_json = value . try_into () . map_err (| e | format ! ("error converting supplied value for functions_filepath_routing_config_json: {e}")) ;
                self
            }
            pub fn headers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.headers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for headers: {e}"));
                self
            }
            pub fn manifest<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.manifest = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for manifest: {e}"));
                self
            }
            pub fn pages_build_output_dir<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pages_build_output_dir = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pages_build_output_dir: {e}")
                });
                self
            }
            pub fn redirects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.redirects = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for redirects: {e}"));
                self
            }
            pub fn routes_json<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.routes_json = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for routes_json: {e}"));
                self
            }
            pub fn worker_bundle<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.worker_bundle = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for worker_bundle: {e}"));
                self
            }
            pub fn worker_js<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.worker_js = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for worker_js: {e}"));
                self
            }
            pub fn wrangler_config_hash<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.wrangler_config_hash = value.try_into().map_err(|e| {
                    format!("error converting supplied value for wrangler_config_hash: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentCreateDeploymentBody>
            for super::PagesDeploymentCreateDeploymentBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentCreateDeploymentBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    branch: value.branch?,
                    commit_dirty: value.commit_dirty?,
                    commit_hash: value.commit_hash?,
                    commit_message: value.commit_message?,
                    functions_filepath_routing_config_json: value
                        .functions_filepath_routing_config_json?,
                    headers: value.headers?,
                    manifest: value.manifest?,
                    pages_build_output_dir: value.pages_build_output_dir?,
                    redirects: value.redirects?,
                    routes_json: value.routes_json?,
                    worker_bundle: value.worker_bundle?,
                    worker_js: value.worker_js?,
                    wrangler_config_hash: value.wrangler_config_hash?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentCreateDeploymentBody>
            for PagesDeploymentCreateDeploymentBody
        {
            fn from(value: super::PagesDeploymentCreateDeploymentBody) -> Self {
                Self {
                    branch: Ok(value.branch),
                    commit_dirty: Ok(value.commit_dirty),
                    commit_hash: Ok(value.commit_hash),
                    commit_message: Ok(value.commit_message),
                    functions_filepath_routing_config_json: Ok(
                        value.functions_filepath_routing_config_json
                    ),
                    headers: Ok(value.headers),
                    manifest: Ok(value.manifest),
                    pages_build_output_dir: Ok(value.pages_build_output_dir),
                    redirects: Ok(value.redirects),
                    routes_json: Ok(value.routes_json),
                    worker_bundle: Ok(value.worker_bundle),
                    worker_js: Ok(value.worker_js),
                    wrangler_config_hash: Ok(value.wrangler_config_hash),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesDeploymentCreateDeploymentBodyCommitDirty {
        #[serde(rename = "true")]
        True,
        #[serde(rename = "false")]
        False,
    }

    impl ::std::fmt::Display for PagesDeploymentCreateDeploymentBodyCommitDirty {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::True => f.write_str("true"),
                Self::False => f.write_str("false"),
            }
        }
    }

    impl ::std::str::FromStr for PagesDeploymentCreateDeploymentBodyCommitDirty {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "true" => Ok(Self::True),
                "false" => Ok(Self::False),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDeploymentCreateDeploymentBodyCommitDirty {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentDeploymentTrigger {
            metadata: ::std::result::Result<
                super::PagesDeploymentDeploymentTriggerMetadata,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                super::PagesDeploymentDeploymentTriggerType,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesDeploymentDeploymentTrigger {
            fn default() -> Self {
                Self {
                    metadata: Err("no value supplied for metadata".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl PagesDeploymentDeploymentTrigger {
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeploymentDeploymentTriggerMetadata>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeploymentDeploymentTriggerType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentDeploymentTrigger>
            for super::PagesDeploymentDeploymentTrigger
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentDeploymentTrigger,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    metadata: value.metadata?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentDeploymentTrigger>
            for PagesDeploymentDeploymentTrigger
        {
            fn from(value: super::PagesDeploymentDeploymentTrigger) -> Self {
                Self {
                    metadata: Ok(value.metadata),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentDeploymentTriggerMetadata {
            branch: ::std::result::Result<::std::string::String, ::std::string::String>,
            commit_dirty: ::std::result::Result<bool, ::std::string::String>,
            commit_hash: ::std::result::Result<::std::string::String, ::std::string::String>,
            commit_message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentDeploymentTriggerMetadata {
            fn default() -> Self {
                Self {
                    branch: Err("no value supplied for branch".to_string()),
                    commit_dirty: Err("no value supplied for commit_dirty".to_string()),
                    commit_hash: Err("no value supplied for commit_hash".to_string()),
                    commit_message: Err("no value supplied for commit_message".to_string()),
                }
            }
        }

        impl PagesDeploymentDeploymentTriggerMetadata {
            pub fn branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.branch = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for branch: {e}"));
                self
            }
            pub fn commit_dirty<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.commit_dirty = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for commit_dirty: {e}"));
                self
            }
            pub fn commit_hash<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.commit_hash = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for commit_hash: {e}"));
                self
            }
            pub fn commit_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.commit_message = value.try_into().map_err(|e| {
                    format!("error converting supplied value for commit_message: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentDeploymentTriggerMetadata>
            for super::PagesDeploymentDeploymentTriggerMetadata
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentDeploymentTriggerMetadata,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    branch: value.branch?,
                    commit_dirty: value.commit_dirty?,
                    commit_hash: value.commit_hash?,
                    commit_message: value.commit_message?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentDeploymentTriggerMetadata>
            for PagesDeploymentDeploymentTriggerMetadata
        {
            fn from(value: super::PagesDeploymentDeploymentTriggerMetadata) -> Self {
                Self {
                    branch: Ok(value.branch),
                    commit_dirty: Ok(value.commit_dirty),
                    commit_hash: Ok(value.commit_hash),
                    commit_message: Ok(value.commit_message),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesDeploymentDeploymentTriggerType {
        #[serde(rename = "github:push")]
        GithubPush,
        #[serde(rename = "ad_hoc")]
        AdHoc,
        #[serde(rename = "deploy_hook")]
        DeployHook,
    }

    impl ::std::fmt::Display for PagesDeploymentDeploymentTriggerType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::GithubPush => f.write_str("github:push"),
                Self::AdHoc => f.write_str("ad_hoc"),
                Self::DeployHook => f.write_str("deploy_hook"),
            }
        }
    }

    impl ::std::str::FromStr for PagesDeploymentDeploymentTriggerType {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "github:push" => Ok(Self::GithubPush),
                "ad_hoc" => Ok(Self::AdHoc),
                "deploy_hook" => Ok(Self::DeployHook),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDeploymentDeploymentTriggerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesDeploymentDeploymentTriggerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesDeploymentDeploymentTriggerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentLog {
            data: ::std::result::Result<
                ::std::vec::Vec<super::PagesDeploymentLogDataItem>,
                ::std::string::String,
            >,
            includes_container_logs: ::std::result::Result<bool, ::std::string::String>,
            total: ::std::result::Result<i64, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentLog {
            fn default() -> Self {
                Self {
                    data: Err("no value supplied for data".to_string()),
                    includes_container_logs: Err(
                        "no value supplied for includes_container_logs".to_string()
                    ),
                    total: Err("no value supplied for total".to_string()),
                }
            }
        }

        impl PagesDeploymentLog {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PagesDeploymentLogDataItem>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for data: {e}"));
                self
            }
            pub fn includes_container_logs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.includes_container_logs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for includes_container_logs: {e}")
                });
                self
            }
            pub fn total<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.total = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentLog> for super::PagesDeploymentLog {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentLog,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    data: value.data?,
                    includes_container_logs: value.includes_container_logs?,
                    total: value.total?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentLog> for PagesDeploymentLog {
            fn from(value: super::PagesDeploymentLog) -> Self {
                Self {
                    data: Ok(value.data),
                    includes_container_logs: Ok(value.includes_container_logs),
                    total: Ok(value.total),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesDeploymentLogDataItem {
            line: ::std::result::Result<::std::string::String, ::std::string::String>,
            ts: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDeploymentLogDataItem {
            fn default() -> Self {
                Self {
                    line: Err("no value supplied for line".to_string()),
                    ts: Err("no value supplied for ts".to_string()),
                }
            }
        }

        impl PagesDeploymentLogDataItem {
            pub fn line<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.line = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for line: {e}"));
                self
            }
            pub fn ts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.ts = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ts: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDeploymentLogDataItem> for super::PagesDeploymentLogDataItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDeploymentLogDataItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    line: value.line?,
                    ts: value.ts?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDeploymentLogDataItem> for PagesDeploymentLogDataItem {
            fn from(value: super::PagesDeploymentLogDataItem) -> Self {
                Self {
                    line: Ok(value.line),
                    ts: Ok(value.ts),
                }
            }
        }

    ///`PagesDeployments`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/pages_deployment"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct PagesDeployments(pub PagesDeployment);

    impl ::std::ops::Deref for PagesDeployments {
        type Target = PagesDeployment;
        fn deref(&self) -> &PagesDeployment {
            &self.0
        }
    }

    impl ::std::convert::From<PagesDeployments> for PagesDeployment {
        fn from(value: PagesDeployments) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<PagesDeployment> for PagesDeployments {
        fn from(value: PagesDeployment) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDomain {
            certificate_authority: ::std::result::Result<
                super::PagesDomainCertificateAuthority,
                ::std::string::String,
            >,
            created_on: ::std::result::Result<::std::string::String, ::std::string::String>,
            domain_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<super::PagesDomainName, ::std::string::String>,
            status: ::std::result::Result<super::PagesDomainStatus, ::std::string::String>,
            validation_data:
                ::std::result::Result<super::PagesDomainValidationData, ::std::string::String>,
            verification_data:
                ::std::result::Result<super::PagesDomainVerificationData, ::std::string::String>,
            zone_tag: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDomain {
            fn default() -> Self {
                Self {
                    certificate_authority: Err(
                        "no value supplied for certificate_authority".to_string()
                    ),
                    created_on: Err("no value supplied for created_on".to_string()),
                    domain_id: Err("no value supplied for domain_id".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    status: Err("no value supplied for status".to_string()),
                    validation_data: Err("no value supplied for validation_data".to_string()),
                    verification_data: Err("no value supplied for verification_data".to_string()),
                    zone_tag: Err("no value supplied for zone_tag".to_string()),
                }
            }
        }

        impl PagesDomain {
            pub fn certificate_authority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainCertificateAuthority>,
                T::Error: ::std::fmt::Display,
            {
                self.certificate_authority = value.try_into().map_err(|e| {
                    format!("error converting supplied value for certificate_authority: {e}")
                });
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn domain_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.domain_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domain_id: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn validation_data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainValidationData>,
                T::Error: ::std::fmt::Display,
            {
                self.validation_data = value.try_into().map_err(|e| {
                    format!("error converting supplied value for validation_data: {e}")
                });
                self
            }
            pub fn verification_data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainVerificationData>,
                T::Error: ::std::fmt::Display,
            {
                self.verification_data = value.try_into().map_err(|e| {
                    format!("error converting supplied value for verification_data: {e}")
                });
                self
            }
            pub fn zone_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.zone_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zone_tag: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDomain> for super::PagesDomain {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDomain,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    certificate_authority: value.certificate_authority?,
                    created_on: value.created_on?,
                    domain_id: value.domain_id?,
                    id: value.id?,
                    name: value.name?,
                    status: value.status?,
                    validation_data: value.validation_data?,
                    verification_data: value.verification_data?,
                    zone_tag: value.zone_tag?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDomain> for PagesDomain {
            fn from(value: super::PagesDomain) -> Self {
                Self {
                    certificate_authority: Ok(value.certificate_authority),
                    created_on: Ok(value.created_on),
                    domain_id: Ok(value.domain_id),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    status: Ok(value.status),
                    validation_data: Ok(value.validation_data),
                    verification_data: Ok(value.verification_data),
                    zone_tag: Ok(value.zone_tag),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesDomainCertificateAuthority {
        #[serde(rename = "google")]
        Google,
        #[serde(rename = "lets_encrypt")]
        LetsEncrypt,
    }

    impl ::std::fmt::Display for PagesDomainCertificateAuthority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Google => f.write_str("google"),
                Self::LetsEncrypt => f.write_str("lets_encrypt"),
            }
        }
    }

    impl ::std::str::FromStr for PagesDomainCertificateAuthority {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "google" => Ok(Self::Google),
                "lets_encrypt" => Ok(Self::LetsEncrypt),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDomainCertificateAuthority {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesDomainCertificateAuthority {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesDomainCertificateAuthority {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The domain name.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The domain name.",
    ///  "examples": [
    ///    "this-is-my-domain-01.com"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct PagesDomainName(::std::string::String);

    impl ::std::ops::Deref for PagesDomainName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<PagesDomainName> for ::std::string::String {
        fn from(value: PagesDomainName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for PagesDomainName {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$")
                        .unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDomainName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesDomainName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesDomainName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for PagesDomainName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::pages::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDomainValidationData {
            error_message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            method: ::std::result::Result<
                super::PagesDomainValidationDataMethod,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                super::PagesDomainValidationDataStatus,
                ::std::string::String,
            >,
            txt_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            txt_value: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesDomainValidationData {
            fn default() -> Self {
                Self {
                    error_message: Ok(Default::default()),
                    method: Err("no value supplied for method".to_string()),
                    status: Err("no value supplied for status".to_string()),
                    txt_name: Ok(Default::default()),
                    txt_value: Ok(Default::default()),
                }
            }
        }

        impl PagesDomainValidationData {
            pub fn error_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.error_message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for error_message: {e}"));
                self
            }
            pub fn method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainValidationDataMethod>,
                T::Error: ::std::fmt::Display,
            {
                self.method = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for method: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainValidationDataStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn txt_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.txt_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for txt_name: {e}"));
                self
            }
            pub fn txt_value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.txt_value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for txt_value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDomainValidationData> for super::PagesDomainValidationData {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDomainValidationData,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    error_message: value.error_message?,
                    method: value.method?,
                    status: value.status?,
                    txt_name: value.txt_name?,
                    txt_value: value.txt_value?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDomainValidationData> for PagesDomainValidationData {
            fn from(value: super::PagesDomainValidationData) -> Self {
                Self {
                    error_message: Ok(value.error_message),
                    method: Ok(value.method),
                    status: Ok(value.status),
                    txt_name: Ok(value.txt_name),
                    txt_value: Ok(value.txt_value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesDomainValidationDataMethod {
        #[serde(rename = "http")]
        Http,
        #[serde(rename = "txt")]
        Txt,
    }

    impl ::std::fmt::Display for PagesDomainValidationDataMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Http => f.write_str("http"),
                Self::Txt => f.write_str("txt"),
            }
        }
    }

    impl ::std::str::FromStr for PagesDomainValidationDataMethod {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "http" => Ok(Self::Http),
                "txt" => Ok(Self::Txt),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDomainValidationDataMethod {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesDomainValidationDataMethod {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesDomainValidationDataMethod {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDomainVerificationData {
            error_message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                super::PagesDomainVerificationDataStatus,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesDomainVerificationData {
            fn default() -> Self {
                Self {
                    error_message: Ok(Default::default()),
                    status: Err("no value supplied for status".to_string()),
                }
            }
        }

        impl PagesDomainVerificationData {
            pub fn error_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.error_message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for error_message: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainVerificationDataStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDomainVerificationData> for super::PagesDomainVerificationData {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDomainVerificationData,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    error_message: value.error_message?,
                    status: value.status?,
                })
            }
        }

        impl ::std::convert::From<super::PagesDomainVerificationData> for PagesDomainVerificationData {
            fn from(value: super::PagesDomainVerificationData) -> Self {
                Self {
                    error_message: Ok(value.error_message),
                    status: Ok(value.status),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesDomainVerificationDataStatus {
        #[serde(rename = "pending")]
        Pending,
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "deactivated")]
        Deactivated,
        #[serde(rename = "blocked")]
        Blocked,
        #[serde(rename = "error")]
        Error,
    }

    impl ::std::fmt::Display for PagesDomainVerificationDataStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Pending => f.write_str("pending"),
                Self::Active => f.write_str("active"),
                Self::Deactivated => f.write_str("deactivated"),
                Self::Blocked => f.write_str("blocked"),
                Self::Error => f.write_str("error"),
            }
        }
    }

    impl ::std::str::FromStr for PagesDomainVerificationDataStatus {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "pending" => Ok(Self::Pending),
                "active" => Ok(Self::Active),
                "deactivated" => Ok(Self::Deactivated),
                "blocked" => Ok(Self::Blocked),
                "error" => Ok(Self::Error),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesDomainVerificationDataStatus {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesDomainVerificationDataStatus {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesDomainVerificationDataStatus {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesDomainsAddDomainBody {
            name: ::std::result::Result<super::PagesDomainName, ::std::string::String>,
        }

        impl ::std::default::Default for PagesDomainsAddDomainBody {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl PagesDomainsAddDomainBody {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDomainName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesDomainsAddDomainBody> for super::PagesDomainsAddDomainBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesDomainsAddDomainBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { name: value.name? })
            }
        }

        impl ::std::convert::From<super::PagesDomainsAddDomainBody> for PagesDomainsAddDomainBody {
            fn from(value: super::PagesDomainsAddDomainBody) -> Self {
                Self {
                    name: Ok(value.name),
                }
            }
        }

    ///Environment variables used for builds and Pages Functions.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Environment variables used for builds and Pages
    /// Functions.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "additionalProperties": {
    ///    "type": [
    ///      "object",
    ///      "null"
    ///    ],
    ///    "oneOf": [
    ///      {
    ///        "$ref": "#/components/schemas/pages_plain_text_env_var"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/pages_secret_text_env_var"
    ///      }
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct PagesEnvVars(
        pub  ::std::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                ::std::option::Option<PagesEnvVarsInnerValue>,
            >,
        >,
    );

    impl ::std::ops::Deref for PagesEnvVars {
        type Target = ::std::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                ::std::option::Option<PagesEnvVarsInnerValue>,
            >,
        >;
        fn deref(
            &self,
        ) -> &::std::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                ::std::option::Option<PagesEnvVarsInnerValue>,
            >,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<PagesEnvVars>
        for ::std::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                ::std::option::Option<PagesEnvVarsInnerValue>,
            >,
        >
    {
        fn from(value: PagesEnvVars) -> Self {
            value.0
        }
    }

    ///`PagesEnvVarsInnerValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/pages_plain_text_env_var"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/pages_secret_text_env_var"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum PagesEnvVarsInnerValue {
        PlainTextEnvVar(PagesPlainTextEnvVar),
        SecretTextEnvVar(PagesSecretTextEnvVar),
    }

    impl ::std::convert::From<PagesPlainTextEnvVar> for PagesEnvVarsInnerValue {
        fn from(value: PagesPlainTextEnvVar) -> Self {
            Self::PlainTextEnvVar(value)
        }
    }

    impl ::std::convert::From<PagesSecretTextEnvVar> for PagesEnvVarsInnerValue {
        fn from(value: PagesSecretTextEnvVar) -> Self {
            Self::SecretTextEnvVar(value)
        }
    }

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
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
    pub struct PagesIdentifier(::std::string::String);

    impl ::std::ops::Deref for PagesIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<PagesIdentifier> for ::std::string::String {
        fn from(value: PagesIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for PagesIdentifier {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesIdentifier {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesIdentifier {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesIdentifier {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for PagesIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::pages::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`PagesMessages`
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
    pub struct PagesMessages(pub ::std::vec::Vec<PagesMessagesItem>);

    impl ::std::ops::Deref for PagesMessages {
        type Target = ::std::vec::Vec<PagesMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<PagesMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<PagesMessages> for ::std::vec::Vec<PagesMessagesItem> {
        fn from(value: PagesMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<PagesMessagesItem>> for PagesMessages {
        fn from(value: ::std::vec::Vec<PagesMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::PagesMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl PagesMessagesItem {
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
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PagesMessagesItemSource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesMessagesItem> for super::PagesMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::PagesMessagesItem> for PagesMessagesItem {
            fn from(value: super::PagesMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl PagesMessagesItemSource {
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesMessagesItemSource> for super::PagesMessagesItemSource {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::PagesMessagesItemSource> for PagesMessagesItemSource {
            fn from(value: super::PagesMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///A plaintext environment variable.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A plaintext environment variable.",
    ///  "examples": [
    ///    {
    ///      "type": "plain_text",
    ///      "value": "hello world"
    ///    }
    ///  ],
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "required": [
    ///    "type",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "plain_text"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "description": "Environment variable value.",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct PagesPlainTextEnvVar(pub ::std::option::Option<PagesPlainTextEnvVarInner>);

    impl ::std::ops::Deref for PagesPlainTextEnvVar {
        type Target = ::std::option::Option<PagesPlainTextEnvVarInner>;
        fn deref(&self) -> &::std::option::Option<PagesPlainTextEnvVarInner> {
            &self.0
        }
    }

    impl ::std::convert::From<PagesPlainTextEnvVar>
        for ::std::option::Option<PagesPlainTextEnvVarInner>
    {
        fn from(value: PagesPlainTextEnvVar) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<PagesPlainTextEnvVarInner>>
        for PagesPlainTextEnvVar
    {
        fn from(value: ::std::option::Option<PagesPlainTextEnvVarInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesPlainTextEnvVarInner {
            type_:
                ::std::result::Result<super::PagesPlainTextEnvVarInnerType, ::std::string::String>,
            value: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesPlainTextEnvVarInner {
            fn default() -> Self {
                Self {
                    type_: Err("no value supplied for type_".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl PagesPlainTextEnvVarInner {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesPlainTextEnvVarInnerType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesPlainTextEnvVarInner> for super::PagesPlainTextEnvVarInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesPlainTextEnvVarInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::PagesPlainTextEnvVarInner> for PagesPlainTextEnvVarInner {
            fn from(value: super::PagesPlainTextEnvVarInner) -> Self {
                Self {
                    type_: Ok(value.type_),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesPlainTextEnvVarInnerType {
        #[serde(rename = "plain_text")]
        PlainText,
    }

    impl ::std::fmt::Display for PagesPlainTextEnvVarInnerType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PlainText => f.write_str("plain_text"),
            }
        }
    }

    impl ::std::str::FromStr for PagesPlainTextEnvVarInnerType {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "plain_text" => Ok(Self::PlainText),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesPlainTextEnvVarInnerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesPlainTextEnvVarInnerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesPlainTextEnvVarInnerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesProject {
            build_config: ::std::result::Result<
                ::std::option::Option<super::PagesBuildConfig>,
                ::std::string::String,
            >,
            canonical_deployment:
                ::std::result::Result<super::PagesDeployment, ::std::string::String>,
            created_on: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            deployment_configs:
                ::std::result::Result<super::PagesProjectDeploymentConfigs, ::std::string::String>,
            domains: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            framework: ::std::result::Result<::std::string::String, ::std::string::String>,
            framework_version: ::std::result::Result<::std::string::String, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            latest_deployment: ::std::result::Result<super::PagesDeployment, ::std::string::String>,
            name: ::std::result::Result<super::PagesProjectName, ::std::string::String>,
            preview_script_name:
                ::std::result::Result<::std::string::String, ::std::string::String>,
            production_branch: ::std::result::Result<::std::string::String, ::std::string::String>,
            production_script_name:
                ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::PagesSource>,
                ::std::string::String,
            >,
            subdomain: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            uses_functions:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PagesProject {
            fn default() -> Self {
                Self {
                    build_config: Ok(Default::default()),
                    canonical_deployment: Err(
                        "no value supplied for canonical_deployment".to_string()
                    ),
                    created_on: Err("no value supplied for created_on".to_string()),
                    deployment_configs: Err("no value supplied for deployment_configs".to_string()),
                    domains: Ok(Default::default()),
                    framework: Err("no value supplied for framework".to_string()),
                    framework_version: Err("no value supplied for framework_version".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    latest_deployment: Err("no value supplied for latest_deployment".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    preview_script_name: Err(
                        "no value supplied for preview_script_name".to_string()
                    ),
                    production_branch: Err("no value supplied for production_branch".to_string()),
                    production_script_name: Err(
                        "no value supplied for production_script_name".to_string()
                    ),
                    source: Ok(Default::default()),
                    subdomain: Ok(Default::default()),
                    uses_functions: Err("no value supplied for uses_functions".to_string()),
                }
            }
        }

        impl PagesProject {
            pub fn build_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PagesBuildConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_config: {e}"));
                self
            }
            pub fn canonical_deployment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeployment>,
                T::Error: ::std::fmt::Display,
            {
                self.canonical_deployment = value.try_into().map_err(|e| {
                    format!("error converting supplied value for canonical_deployment: {e}")
                });
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn deployment_configs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesProjectDeploymentConfigs>,
                T::Error: ::std::fmt::Display,
            {
                self.deployment_configs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deployment_configs: {e}")
                });
                self
            }
            pub fn domains<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.domains = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for domains: {e}"));
                self
            }
            pub fn framework<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.framework = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for framework: {e}"));
                self
            }
            pub fn framework_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.framework_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for framework_version: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn latest_deployment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeployment>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_deployment = value.try_into().map_err(|e| {
                    format!("error converting supplied value for latest_deployment: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesProjectName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn preview_script_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_script_name = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_script_name: {e}")
                });
                self
            }
            pub fn production_branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.production_branch = value.try_into().map_err(|e| {
                    format!("error converting supplied value for production_branch: {e}")
                });
                self
            }
            pub fn production_script_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.production_script_name = value.try_into().map_err(|e| {
                    format!("error converting supplied value for production_script_name: {e}")
                });
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PagesSource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
            pub fn subdomain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.subdomain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subdomain: {e}"));
                self
            }
            pub fn uses_functions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.uses_functions = value.try_into().map_err(|e| {
                    format!("error converting supplied value for uses_functions: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProject> for super::PagesProject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    build_config: value.build_config?,
                    canonical_deployment: value.canonical_deployment?,
                    created_on: value.created_on?,
                    deployment_configs: value.deployment_configs?,
                    domains: value.domains?,
                    framework: value.framework?,
                    framework_version: value.framework_version?,
                    id: value.id?,
                    latest_deployment: value.latest_deployment?,
                    name: value.name?,
                    preview_script_name: value.preview_script_name?,
                    production_branch: value.production_branch?,
                    production_script_name: value.production_script_name?,
                    source: value.source?,
                    subdomain: value.subdomain?,
                    uses_functions: value.uses_functions?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProject> for PagesProject {
            fn from(value: super::PagesProject) -> Self {
                Self {
                    build_config: Ok(value.build_config),
                    canonical_deployment: Ok(value.canonical_deployment),
                    created_on: Ok(value.created_on),
                    deployment_configs: Ok(value.deployment_configs),
                    domains: Ok(value.domains),
                    framework: Ok(value.framework),
                    framework_version: Ok(value.framework_version),
                    id: Ok(value.id),
                    latest_deployment: Ok(value.latest_deployment),
                    name: Ok(value.name),
                    preview_script_name: Ok(value.preview_script_name),
                    production_branch: Ok(value.production_branch),
                    production_script_name: Ok(value.production_script_name),
                    source: Ok(value.source),
                    subdomain: Ok(value.subdomain),
                    uses_functions: Ok(value.uses_functions),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectCreateProjectBodyBuildConfig {
            build_caching:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            build_command: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            destination_dir: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            root_dir: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            web_analytics_tag: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            web_analytics_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectCreateProjectBodyBuildConfig {
            fn default() -> Self {
                Self {
                    build_caching: Ok(Default::default()),
                    build_command: Ok(Default::default()),
                    destination_dir: Ok(Default::default()),
                    root_dir: Ok(Default::default()),
                    web_analytics_tag: Ok(Default::default()),
                    web_analytics_token: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectCreateProjectBodyBuildConfig {
            pub fn build_caching<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_caching = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_caching: {e}"));
                self
            }
            pub fn build_command<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_command = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_command: {e}"));
                self
            }
            pub fn destination_dir<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.destination_dir = value.try_into().map_err(|e| {
                    format!("error converting supplied value for destination_dir: {e}")
                });
                self
            }
            pub fn root_dir<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.root_dir = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for root_dir: {e}"));
                self
            }
            pub fn web_analytics_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.web_analytics_tag = value.try_into().map_err(|e| {
                    format!("error converting supplied value for web_analytics_tag: {e}")
                });
                self
            }
            pub fn web_analytics_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.web_analytics_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for web_analytics_token: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectCreateProjectBodyBuildConfig>
            for super::PagesProjectCreateProjectBodyBuildConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectCreateProjectBodyBuildConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    build_caching: value.build_caching?,
                    build_command: value.build_command?,
                    destination_dir: value.destination_dir?,
                    root_dir: value.root_dir?,
                    web_analytics_tag: value.web_analytics_tag?,
                    web_analytics_token: value.web_analytics_token?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectCreateProjectBodyBuildConfig>
            for PagesProjectCreateProjectBodyBuildConfig
        {
            fn from(value: super::PagesProjectCreateProjectBodyBuildConfig) -> Self {
                Self {
                    build_caching: Ok(value.build_caching),
                    build_command: Ok(value.build_command),
                    destination_dir: Ok(value.destination_dir),
                    root_dir: Ok(value.root_dir),
                    web_analytics_tag: Ok(value.web_analytics_tag),
                    web_analytics_token: Ok(value.web_analytics_token),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectCreateProjectBodyDeploymentConfigs {
            preview: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                ::std::string::String,
            >,
            production: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectCreateProjectBodyDeploymentConfigs {
            fn default() -> Self {
                Self {
                    preview: Ok(Default::default()),
                    production: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectCreateProjectBodyDeploymentConfigs {
            pub fn preview<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.preview = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for preview: {e}"));
                self
            }
            pub fn production<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.production = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for production: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectCreateProjectBodyDeploymentConfigs>
            for super::PagesProjectCreateProjectBodyDeploymentConfigs
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectCreateProjectBodyDeploymentConfigs,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    preview: value.preview?,
                    production: value.production?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectCreateProjectBodyDeploymentConfigs>
            for PagesProjectCreateProjectBodyDeploymentConfigs
        {
            fn from(value: super::PagesProjectCreateProjectBodyDeploymentConfigs) -> Self {
                Self {
                    preview: Ok(value.preview),
                    production: Ok(value.production),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectCreateProjectBodySource {
            config: ::std::result::Result<
                super::PagesProjectCreateProjectBodySourceConfig,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                super::PagesProjectCreateProjectBodySourceType,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectCreateProjectBodySource {
            fn default() -> Self {
                Self {
                    config: Err("no value supplied for config".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl PagesProjectCreateProjectBodySource {
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesProjectCreateProjectBodySourceConfig>,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesProjectCreateProjectBodySourceType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectCreateProjectBodySource>
            for super::PagesProjectCreateProjectBodySource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectCreateProjectBodySource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    config: value.config?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectCreateProjectBodySource>
            for PagesProjectCreateProjectBodySource
        {
            fn from(value: super::PagesProjectCreateProjectBodySource) -> Self {
                Self {
                    config: Ok(value.config),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectCreateProjectBodySourceConfig {
            deployments_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            owner: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            owner_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            path_excludes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            path_includes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            pr_comments_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            preview_branch_excludes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            preview_branch_includes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            preview_deployment_setting: ::std::result::Result<
                ::std::option::Option<
                    super::PagesProjectCreateProjectBodySourceConfigPreviewDeploymentSetting,
                >,
                ::std::string::String,
            >,
            production_branch: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            production_deployments_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            repo_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            repo_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectCreateProjectBodySourceConfig {
            fn default() -> Self {
                Self {
                    deployments_enabled: Ok(Default::default()),
                    owner: Ok(Default::default()),
                    owner_id: Ok(Default::default()),
                    path_excludes: Ok(Default::default()),
                    path_includes: Ok(Default::default()),
                    pr_comments_enabled: Ok(Default::default()),
                    preview_branch_excludes: Ok(Default::default()),
                    preview_branch_includes: Ok(Default::default()),
                    preview_deployment_setting: Ok(Default::default()),
                    production_branch: Ok(Default::default()),
                    production_deployments_enabled: Ok(Default::default()),
                    repo_id: Ok(Default::default()),
                    repo_name: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectCreateProjectBodySourceConfig {
            pub fn deployments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.deployments_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deployments_enabled: {e}")
                });
                self
            }
            pub fn owner<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.owner = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for owner: {e}"));
                self
            }
            pub fn owner_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.owner_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for owner_id: {e}"));
                self
            }
            pub fn path_excludes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_excludes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_excludes: {e}"));
                self
            }
            pub fn path_includes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_includes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_includes: {e}"));
                self
            }
            pub fn pr_comments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.pr_comments_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pr_comments_enabled: {e}")
                });
                self
            }
            pub fn preview_branch_excludes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_branch_excludes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_branch_excludes: {e}")
                });
                self
            }
            pub fn preview_branch_includes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_branch_includes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_branch_includes: {e}")
                });
                self
            }
            pub fn preview_deployment_setting<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::PagesProjectCreateProjectBodySourceConfigPreviewDeploymentSetting,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.preview_deployment_setting = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_deployment_setting: {e}")
                });
                self
            }
            pub fn production_branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.production_branch = value.try_into().map_err(|e| {
                    format!("error converting supplied value for production_branch: {e}")
                });
                self
            }
            pub fn production_deployments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.production_deployments_enabled = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for production_deployments_enabled: {e}"
                    )
                });
                self
            }
            pub fn repo_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.repo_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for repo_id: {e}"));
                self
            }
            pub fn repo_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.repo_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for repo_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectCreateProjectBodySourceConfig>
            for super::PagesProjectCreateProjectBodySourceConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectCreateProjectBodySourceConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    deployments_enabled: value.deployments_enabled?,
                    owner: value.owner?,
                    owner_id: value.owner_id?,
                    path_excludes: value.path_excludes?,
                    path_includes: value.path_includes?,
                    pr_comments_enabled: value.pr_comments_enabled?,
                    preview_branch_excludes: value.preview_branch_excludes?,
                    preview_branch_includes: value.preview_branch_includes?,
                    preview_deployment_setting: value.preview_deployment_setting?,
                    production_branch: value.production_branch?,
                    production_deployments_enabled: value.production_deployments_enabled?,
                    repo_id: value.repo_id?,
                    repo_name: value.repo_name?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectCreateProjectBodySourceConfig>
            for PagesProjectCreateProjectBodySourceConfig
        {
            fn from(value: super::PagesProjectCreateProjectBodySourceConfig) -> Self {
                Self {
                    deployments_enabled: Ok(value.deployments_enabled),
                    owner: Ok(value.owner),
                    owner_id: Ok(value.owner_id),
                    path_excludes: Ok(value.path_excludes),
                    path_includes: Ok(value.path_includes),
                    pr_comments_enabled: Ok(value.pr_comments_enabled),
                    preview_branch_excludes: Ok(value.preview_branch_excludes),
                    preview_branch_includes: Ok(value.preview_branch_includes),
                    preview_deployment_setting: Ok(value.preview_deployment_setting),
                    production_branch: Ok(value.production_branch),
                    production_deployments_enabled: Ok(value.production_deployments_enabled),
                    repo_id: Ok(value.repo_id),
                    repo_name: Ok(value.repo_name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesProjectCreateProjectBodySourceConfigPreviewDeploymentSetting {
        #[serde(rename = "all")]
        All,
        #[serde(rename = "none")]
        None,
        #[serde(rename = "custom")]
        Custom,
    }

    impl ::std::fmt::Display for PagesProjectCreateProjectBodySourceConfigPreviewDeploymentSetting {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::All => f.write_str("all"),
                Self::None => f.write_str("none"),
                Self::Custom => f.write_str("custom"),
            }
        }
    }

    impl ::std::str::FromStr for PagesProjectCreateProjectBodySourceConfigPreviewDeploymentSetting {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "all" => Ok(Self::All),
                "none" => Ok(Self::None),
                "custom" => Ok(Self::Custom),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesProjectDeploymentConfigs {
            preview:
                ::std::result::Result<super::PagesDeploymentConfigValues, ::std::string::String>,
            production:
                ::std::result::Result<super::PagesDeploymentConfigValues, ::std::string::String>,
        }

        impl ::std::default::Default for PagesProjectDeploymentConfigs {
            fn default() -> Self {
                Self {
                    preview: Err("no value supplied for preview".to_string()),
                    production: Err("no value supplied for production".to_string()),
                }
            }
        }

        impl PagesProjectDeploymentConfigs {
            pub fn preview<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeploymentConfigValues>,
                T::Error: ::std::fmt::Display,
            {
                self.preview = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for preview: {e}"));
                self
            }
            pub fn production<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesDeploymentConfigValues>,
                T::Error: ::std::fmt::Display,
            {
                self.production = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for production: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectDeploymentConfigs>
            for super::PagesProjectDeploymentConfigs
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectDeploymentConfigs,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    preview: value.preview?,
                    production: value.production?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectDeploymentConfigs> for PagesProjectDeploymentConfigs {
            fn from(value: super::PagesProjectDeploymentConfigs) -> Self {
                Self {
                    preview: Ok(value.preview),
                    production: Ok(value.production),
                }
            }
        }

    ///Name of the project.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Name of the project.",
    ///  "examples": [
    ///    "this-is-my-project-01"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[a-z0-9][a-z0-9-]*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct PagesProjectName(::std::string::String);

    impl ::std::ops::Deref for PagesProjectName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<PagesProjectName> for ::std::string::String {
        fn from(value: PagesProjectName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for PagesProjectName {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9][a-z0-9-]*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9][a-z0-9-]*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesProjectName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesProjectName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesProjectName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for PagesProjectName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::pages::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`PagesProjectObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/pages_project"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct PagesProjectObject(pub PagesProject);

    impl ::std::ops::Deref for PagesProjectObject {
        type Target = PagesProject;
        fn deref(&self) -> &PagesProject {
            &self.0
        }
    }

    impl ::std::convert::From<PagesProjectObject> for PagesProject {
        fn from(value: PagesProjectObject) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<PagesProject> for PagesProjectObject {
        fn from(value: PagesProject) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesProjectUpdateProjectBody {
            build_config: ::std::result::Result<
                ::std::option::Option<super::PagesProjectUpdateProjectBodyBuildConfig>,
                ::std::string::String,
            >,
            deployment_configs: ::std::result::Result<
                ::std::option::Option<super::PagesProjectUpdateProjectBodyDeploymentConfigs>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            production_branch: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::PagesProjectUpdateProjectBodySource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectUpdateProjectBody {
            fn default() -> Self {
                Self {
                    build_config: Ok(Default::default()),
                    deployment_configs: Ok(Default::default()),
                    name: Ok(Default::default()),
                    production_branch: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectUpdateProjectBody {
            pub fn build_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesProjectUpdateProjectBodyBuildConfig>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.build_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_config: {e}"));
                self
            }
            pub fn deployment_configs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesProjectUpdateProjectBodyDeploymentConfigs>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.deployment_configs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deployment_configs: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn production_branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.production_branch = value.try_into().map_err(|e| {
                    format!("error converting supplied value for production_branch: {e}")
                });
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesProjectUpdateProjectBodySource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectUpdateProjectBody>
            for super::PagesProjectUpdateProjectBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectUpdateProjectBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    build_config: value.build_config?,
                    deployment_configs: value.deployment_configs?,
                    name: value.name?,
                    production_branch: value.production_branch?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectUpdateProjectBody> for PagesProjectUpdateProjectBody {
            fn from(value: super::PagesProjectUpdateProjectBody) -> Self {
                Self {
                    build_config: Ok(value.build_config),
                    deployment_configs: Ok(value.deployment_configs),
                    name: Ok(value.name),
                    production_branch: Ok(value.production_branch),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectUpdateProjectBodyBuildConfig {
            build_caching:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            build_command: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            destination_dir: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            root_dir: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            web_analytics_tag: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            web_analytics_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectUpdateProjectBodyBuildConfig {
            fn default() -> Self {
                Self {
                    build_caching: Ok(Default::default()),
                    build_command: Ok(Default::default()),
                    destination_dir: Ok(Default::default()),
                    root_dir: Ok(Default::default()),
                    web_analytics_tag: Ok(Default::default()),
                    web_analytics_token: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectUpdateProjectBodyBuildConfig {
            pub fn build_caching<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_caching = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_caching: {e}"));
                self
            }
            pub fn build_command<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.build_command = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for build_command: {e}"));
                self
            }
            pub fn destination_dir<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.destination_dir = value.try_into().map_err(|e| {
                    format!("error converting supplied value for destination_dir: {e}")
                });
                self
            }
            pub fn root_dir<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.root_dir = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for root_dir: {e}"));
                self
            }
            pub fn web_analytics_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.web_analytics_tag = value.try_into().map_err(|e| {
                    format!("error converting supplied value for web_analytics_tag: {e}")
                });
                self
            }
            pub fn web_analytics_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.web_analytics_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for web_analytics_token: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectUpdateProjectBodyBuildConfig>
            for super::PagesProjectUpdateProjectBodyBuildConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectUpdateProjectBodyBuildConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    build_caching: value.build_caching?,
                    build_command: value.build_command?,
                    destination_dir: value.destination_dir?,
                    root_dir: value.root_dir?,
                    web_analytics_tag: value.web_analytics_tag?,
                    web_analytics_token: value.web_analytics_token?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectUpdateProjectBodyBuildConfig>
            for PagesProjectUpdateProjectBodyBuildConfig
        {
            fn from(value: super::PagesProjectUpdateProjectBodyBuildConfig) -> Self {
                Self {
                    build_caching: Ok(value.build_caching),
                    build_command: Ok(value.build_command),
                    destination_dir: Ok(value.destination_dir),
                    root_dir: Ok(value.root_dir),
                    web_analytics_tag: Ok(value.web_analytics_tag),
                    web_analytics_token: Ok(value.web_analytics_token),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectUpdateProjectBodyDeploymentConfigs {
            preview: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                ::std::string::String,
            >,
            production: ::std::result::Result<
                ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectUpdateProjectBodyDeploymentConfigs {
            fn default() -> Self {
                Self {
                    preview: Ok(Default::default()),
                    production: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectUpdateProjectBodyDeploymentConfigs {
            pub fn preview<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.preview = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for preview: {e}"));
                self
            }
            pub fn production<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PagesDeploymentConfigValuesRequest>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.production = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for production: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectUpdateProjectBodyDeploymentConfigs>
            for super::PagesProjectUpdateProjectBodyDeploymentConfigs
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectUpdateProjectBodyDeploymentConfigs,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    preview: value.preview?,
                    production: value.production?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectUpdateProjectBodyDeploymentConfigs>
            for PagesProjectUpdateProjectBodyDeploymentConfigs
        {
            fn from(value: super::PagesProjectUpdateProjectBodyDeploymentConfigs) -> Self {
                Self {
                    preview: Ok(value.preview),
                    production: Ok(value.production),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectUpdateProjectBodySource {
            config: ::std::result::Result<
                super::PagesProjectUpdateProjectBodySourceConfig,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                super::PagesProjectUpdateProjectBodySourceType,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectUpdateProjectBodySource {
            fn default() -> Self {
                Self {
                    config: Err("no value supplied for config".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl PagesProjectUpdateProjectBodySource {
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesProjectUpdateProjectBodySourceConfig>,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesProjectUpdateProjectBodySourceType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectUpdateProjectBodySource>
            for super::PagesProjectUpdateProjectBodySource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectUpdateProjectBodySource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    config: value.config?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectUpdateProjectBodySource>
            for PagesProjectUpdateProjectBodySource
        {
            fn from(value: super::PagesProjectUpdateProjectBodySource) -> Self {
                Self {
                    config: Ok(value.config),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesProjectUpdateProjectBodySourceConfig {
            deployments_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            owner: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            owner_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            path_excludes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            path_includes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            pr_comments_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            preview_branch_excludes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            preview_branch_includes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            preview_deployment_setting: ::std::result::Result<
                ::std::option::Option<
                    super::PagesProjectUpdateProjectBodySourceConfigPreviewDeploymentSetting,
                >,
                ::std::string::String,
            >,
            production_branch: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            production_deployments_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            repo_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            repo_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PagesProjectUpdateProjectBodySourceConfig {
            fn default() -> Self {
                Self {
                    deployments_enabled: Ok(Default::default()),
                    owner: Ok(Default::default()),
                    owner_id: Ok(Default::default()),
                    path_excludes: Ok(Default::default()),
                    path_includes: Ok(Default::default()),
                    pr_comments_enabled: Ok(Default::default()),
                    preview_branch_excludes: Ok(Default::default()),
                    preview_branch_includes: Ok(Default::default()),
                    preview_deployment_setting: Ok(Default::default()),
                    production_branch: Ok(Default::default()),
                    production_deployments_enabled: Ok(Default::default()),
                    repo_id: Ok(Default::default()),
                    repo_name: Ok(Default::default()),
                }
            }
        }

        impl PagesProjectUpdateProjectBodySourceConfig {
            pub fn deployments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.deployments_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deployments_enabled: {e}")
                });
                self
            }
            pub fn owner<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.owner = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for owner: {e}"));
                self
            }
            pub fn owner_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.owner_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for owner_id: {e}"));
                self
            }
            pub fn path_excludes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_excludes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_excludes: {e}"));
                self
            }
            pub fn path_includes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_includes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_includes: {e}"));
                self
            }
            pub fn pr_comments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.pr_comments_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pr_comments_enabled: {e}")
                });
                self
            }
            pub fn preview_branch_excludes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_branch_excludes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_branch_excludes: {e}")
                });
                self
            }
            pub fn preview_branch_includes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_branch_includes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_branch_includes: {e}")
                });
                self
            }
            pub fn preview_deployment_setting<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::PagesProjectUpdateProjectBodySourceConfigPreviewDeploymentSetting,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.preview_deployment_setting = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_deployment_setting: {e}")
                });
                self
            }
            pub fn production_branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.production_branch = value.try_into().map_err(|e| {
                    format!("error converting supplied value for production_branch: {e}")
                });
                self
            }
            pub fn production_deployments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.production_deployments_enabled = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for production_deployments_enabled: {e}"
                    )
                });
                self
            }
            pub fn repo_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.repo_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for repo_id: {e}"));
                self
            }
            pub fn repo_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.repo_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for repo_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesProjectUpdateProjectBodySourceConfig>
            for super::PagesProjectUpdateProjectBodySourceConfig
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesProjectUpdateProjectBodySourceConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    deployments_enabled: value.deployments_enabled?,
                    owner: value.owner?,
                    owner_id: value.owner_id?,
                    path_excludes: value.path_excludes?,
                    path_includes: value.path_includes?,
                    pr_comments_enabled: value.pr_comments_enabled?,
                    preview_branch_excludes: value.preview_branch_excludes?,
                    preview_branch_includes: value.preview_branch_includes?,
                    preview_deployment_setting: value.preview_deployment_setting?,
                    production_branch: value.production_branch?,
                    production_deployments_enabled: value.production_deployments_enabled?,
                    repo_id: value.repo_id?,
                    repo_name: value.repo_name?,
                })
            }
        }

        impl ::std::convert::From<super::PagesProjectUpdateProjectBodySourceConfig>
            for PagesProjectUpdateProjectBodySourceConfig
        {
            fn from(value: super::PagesProjectUpdateProjectBodySourceConfig) -> Self {
                Self {
                    deployments_enabled: Ok(value.deployments_enabled),
                    owner: Ok(value.owner),
                    owner_id: Ok(value.owner_id),
                    path_excludes: Ok(value.path_excludes),
                    path_includes: Ok(value.path_includes),
                    pr_comments_enabled: Ok(value.pr_comments_enabled),
                    preview_branch_excludes: Ok(value.preview_branch_excludes),
                    preview_branch_includes: Ok(value.preview_branch_includes),
                    preview_deployment_setting: Ok(value.preview_deployment_setting),
                    production_branch: Ok(value.production_branch),
                    production_deployments_enabled: Ok(value.production_deployments_enabled),
                    repo_id: Ok(value.repo_id),
                    repo_name: Ok(value.repo_name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesProjectUpdateProjectBodySourceConfigPreviewDeploymentSetting {
        #[serde(rename = "all")]
        All,
        #[serde(rename = "none")]
        None,
        #[serde(rename = "custom")]
        Custom,
    }

    impl ::std::fmt::Display for PagesProjectUpdateProjectBodySourceConfigPreviewDeploymentSetting {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::All => f.write_str("all"),
                Self::None => f.write_str("none"),
                Self::Custom => f.write_str("custom"),
            }
        }
    }

    impl ::std::str::FromStr for PagesProjectUpdateProjectBodySourceConfigPreviewDeploymentSetting {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "all" => Ok(Self::All),
                "none" => Ok(Self::None),
                "custom" => Ok(Self::Custom),
                _ => Err("invalid value".into()),
            }
        }
    }

    ///An encrypted environment variable.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An encrypted environment variable.",
    ///  "examples": [
    ///    {
    ///      "type": "secret_text",
    ///      "value": ""
    ///    }
    ///  ],
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "required": [
    ///    "type",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "secret_text"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "description": "Secret value.",
    ///      "type": "string",
    ///      "x-sensitive": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct PagesSecretTextEnvVar(pub ::std::option::Option<PagesSecretTextEnvVarInner>);

    impl ::std::ops::Deref for PagesSecretTextEnvVar {
        type Target = ::std::option::Option<PagesSecretTextEnvVarInner>;
        fn deref(&self) -> &::std::option::Option<PagesSecretTextEnvVarInner> {
            &self.0
        }
    }

    impl ::std::convert::From<PagesSecretTextEnvVar>
        for ::std::option::Option<PagesSecretTextEnvVarInner>
    {
        fn from(value: PagesSecretTextEnvVar) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<PagesSecretTextEnvVarInner>>
        for PagesSecretTextEnvVar
    {
        fn from(value: ::std::option::Option<PagesSecretTextEnvVarInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesSecretTextEnvVarInner {
            type_:
                ::std::result::Result<super::PagesSecretTextEnvVarInnerType, ::std::string::String>,
            value: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesSecretTextEnvVarInner {
            fn default() -> Self {
                Self {
                    type_: Err("no value supplied for type_".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl PagesSecretTextEnvVarInner {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesSecretTextEnvVarInnerType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesSecretTextEnvVarInner> for super::PagesSecretTextEnvVarInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesSecretTextEnvVarInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::PagesSecretTextEnvVarInner> for PagesSecretTextEnvVarInner {
            fn from(value: super::PagesSecretTextEnvVarInner) -> Self {
                Self {
                    type_: Ok(value.type_),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesSecretTextEnvVarInnerType {
        #[serde(rename = "secret_text")]
        SecretText,
    }

    impl ::std::fmt::Display for PagesSecretTextEnvVarInnerType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::SecretText => f.write_str("secret_text"),
            }
        }
    }

    impl ::std::str::FromStr for PagesSecretTextEnvVarInnerType {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "secret_text" => Ok(Self::SecretText),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesSecretTextEnvVarInnerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesSecretTextEnvVarInnerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesSecretTextEnvVarInnerType {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesSource {
            config: ::std::result::Result<super::PagesSourceConfig, ::std::string::String>,
            type_: ::std::result::Result<super::PagesSourceType, ::std::string::String>,
        }

        impl ::std::default::Default for PagesSource {
            fn default() -> Self {
                Self {
                    config: Err("no value supplied for config".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl PagesSource {
            pub fn config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesSourceConfig>,
                T::Error: ::std::fmt::Display,
            {
                self.config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for config: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesSourceType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesSource> for super::PagesSource {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    config: value.config?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::PagesSource> for PagesSource {
            fn from(value: super::PagesSource) -> Self {
                Self {
                    config: Ok(value.config),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PagesSourceConfig {
            deployments_enabled: ::std::result::Result<bool, ::std::string::String>,
            owner: ::std::result::Result<::std::string::String, ::std::string::String>,
            owner_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            path_excludes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            path_includes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            pr_comments_enabled: ::std::result::Result<bool, ::std::string::String>,
            preview_branch_excludes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            preview_branch_includes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            preview_deployment_setting: ::std::result::Result<
                super::PagesSourceConfigPreviewDeploymentSetting,
                ::std::string::String,
            >,
            production_branch: ::std::result::Result<::std::string::String, ::std::string::String>,
            production_deployments_enabled: ::std::result::Result<bool, ::std::string::String>,
            repo_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            repo_name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for PagesSourceConfig {
            fn default() -> Self {
                Self {
                    deployments_enabled: Err(
                        "no value supplied for deployments_enabled".to_string()
                    ),
                    owner: Err("no value supplied for owner".to_string()),
                    owner_id: Err("no value supplied for owner_id".to_string()),
                    path_excludes: Err("no value supplied for path_excludes".to_string()),
                    path_includes: Err("no value supplied for path_includes".to_string()),
                    pr_comments_enabled: Err(
                        "no value supplied for pr_comments_enabled".to_string()
                    ),
                    preview_branch_excludes: Err(
                        "no value supplied for preview_branch_excludes".to_string()
                    ),
                    preview_branch_includes: Err(
                        "no value supplied for preview_branch_includes".to_string()
                    ),
                    preview_deployment_setting: Err(
                        "no value supplied for preview_deployment_setting".to_string(),
                    ),
                    production_branch: Err("no value supplied for production_branch".to_string()),
                    production_deployments_enabled: Err(
                        "no value supplied for production_deployments_enabled".to_string(),
                    ),
                    repo_id: Err("no value supplied for repo_id".to_string()),
                    repo_name: Err("no value supplied for repo_name".to_string()),
                }
            }
        }

        impl PagesSourceConfig {
            pub fn deployments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.deployments_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for deployments_enabled: {e}")
                });
                self
            }
            pub fn owner<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.owner = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for owner: {e}"));
                self
            }
            pub fn owner_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.owner_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for owner_id: {e}"));
                self
            }
            pub fn path_excludes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_excludes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_excludes: {e}"));
                self
            }
            pub fn path_includes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path_includes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path_includes: {e}"));
                self
            }
            pub fn pr_comments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.pr_comments_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pr_comments_enabled: {e}")
                });
                self
            }
            pub fn preview_branch_excludes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_branch_excludes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_branch_excludes: {e}")
                });
                self
            }
            pub fn preview_branch_includes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_branch_includes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_branch_includes: {e}")
                });
                self
            }
            pub fn preview_deployment_setting<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesSourceConfigPreviewDeploymentSetting>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_deployment_setting = value.try_into().map_err(|e| {
                    format!("error converting supplied value for preview_deployment_setting: {e}")
                });
                self
            }
            pub fn production_branch<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.production_branch = value.try_into().map_err(|e| {
                    format!("error converting supplied value for production_branch: {e}")
                });
                self
            }
            pub fn production_deployments_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.production_deployments_enabled = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for production_deployments_enabled: {e}"
                    )
                });
                self
            }
            pub fn repo_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.repo_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for repo_id: {e}"));
                self
            }
            pub fn repo_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.repo_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for repo_name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesSourceConfig> for super::PagesSourceConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesSourceConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    deployments_enabled: value.deployments_enabled?,
                    owner: value.owner?,
                    owner_id: value.owner_id?,
                    path_excludes: value.path_excludes?,
                    path_includes: value.path_includes?,
                    pr_comments_enabled: value.pr_comments_enabled?,
                    preview_branch_excludes: value.preview_branch_excludes?,
                    preview_branch_includes: value.preview_branch_includes?,
                    preview_deployment_setting: value.preview_deployment_setting?,
                    production_branch: value.production_branch?,
                    production_deployments_enabled: value.production_deployments_enabled?,
                    repo_id: value.repo_id?,
                    repo_name: value.repo_name?,
                })
            }
        }

        impl ::std::convert::From<super::PagesSourceConfig> for PagesSourceConfig {
            fn from(value: super::PagesSourceConfig) -> Self {
                Self {
                    deployments_enabled: Ok(value.deployments_enabled),
                    owner: Ok(value.owner),
                    owner_id: Ok(value.owner_id),
                    path_excludes: Ok(value.path_excludes),
                    path_includes: Ok(value.path_includes),
                    pr_comments_enabled: Ok(value.pr_comments_enabled),
                    preview_branch_excludes: Ok(value.preview_branch_excludes),
                    preview_branch_includes: Ok(value.preview_branch_includes),
                    preview_deployment_setting: Ok(value.preview_deployment_setting),
                    production_branch: Ok(value.production_branch),
                    production_deployments_enabled: Ok(value.production_deployments_enabled),
                    repo_id: Ok(value.repo_id),
                    repo_name: Ok(value.repo_name),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesSourceConfigPreviewDeploymentSetting {
        #[serde(rename = "all")]
        All,
        #[serde(rename = "none")]
        None,
        #[serde(rename = "custom")]
        Custom,
    }

    impl ::std::fmt::Display for PagesSourceConfigPreviewDeploymentSetting {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::All => f.write_str("all"),
                Self::None => f.write_str("none"),
                Self::Custom => f.write_str("custom"),
            }
        }
    }

    impl ::std::str::FromStr for PagesSourceConfigPreviewDeploymentSetting {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "all" => Ok(Self::All),
                "none" => Ok(Self::None),
                "custom" => Ok(Self::Custom),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesSourceConfigPreviewDeploymentSetting {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesSourceConfigPreviewDeploymentSetting {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesSourceConfigPreviewDeploymentSetting {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PagesStage {
            ended_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::PagesStageName, ::std::string::String>,
            started_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            status: ::std::result::Result<super::PagesStageStatus, ::std::string::String>,
        }

        impl ::std::default::Default for PagesStage {
            fn default() -> Self {
                Self {
                    ended_on: Err("no value supplied for ended_on".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    started_on: Err("no value supplied for started_on".to_string()),
                    status: Err("no value supplied for status".to_string()),
                }
            }
        }

        impl PagesStage {
            pub fn ended_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.ended_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ended_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesStageName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn started_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.started_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for started_on: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PagesStageStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PagesStage> for super::PagesStage {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PagesStage,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ended_on: value.ended_on?,
                    name: value.name?,
                    started_on: value.started_on?,
                    status: value.status?,
                })
            }
        }

        impl ::std::convert::From<super::PagesStage> for PagesStage {
            fn from(value: super::PagesStage) -> Self {
                Self {
                    ended_on: Ok(value.ended_on),
                    name: Ok(value.name),
                    started_on: Ok(value.started_on),
                    status: Ok(value.status),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PagesStageName {
        #[serde(rename = "queued")]
        Queued,
        #[serde(rename = "initialize")]
        Initialize,
        #[serde(rename = "clone_repo")]
        CloneRepo,
        #[serde(rename = "build")]
        Build,
        #[serde(rename = "deploy")]
        Deploy,
    }

    impl ::std::fmt::Display for PagesStageName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Queued => f.write_str("queued"),
                Self::Initialize => f.write_str("initialize"),
                Self::CloneRepo => f.write_str("clone_repo"),
                Self::Build => f.write_str("build"),
                Self::Deploy => f.write_str("deploy"),
            }
        }
    }

    impl ::std::str::FromStr for PagesStageName {
        type Err = crate::pages::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            match value {
                "queued" => Ok(Self::Queued),
                "initialize" => Ok(Self::Initialize),
                "clone_repo" => Ok(Self::CloneRepo),
                "build" => Ok(Self::Build),
                "deploy" => Ok(Self::Deploy),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PagesStageName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PagesStageName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PagesStageName {
        type Error = crate::pages::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pages::types::error::ConversionError> {
            value.parse()
        }
    }
