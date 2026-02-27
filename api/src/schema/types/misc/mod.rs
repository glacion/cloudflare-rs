use crate::schema::types::*;

        #[derive(Clone, Debug)]
        pub struct SchemaValidationBulkEditPerOperationSettingsBodyValue {
            mitigation_action: ::std::result::Result<
                ::std::option::Option<
                    super::SchemaValidationBulkEditPerOperationSettingsBodyValueMitigationAction,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SchemaValidationBulkEditPerOperationSettingsBodyValue {
            fn default() -> Self {
                Self {
                    mitigation_action: Ok(Default::default()),
                }
            }
        }

        impl SchemaValidationBulkEditPerOperationSettingsBodyValue {
            pub fn mitigation_action < T > (mut self , value : T) -> Self where T : :: std :: convert :: TryInto < :: std :: option :: Option < super :: SchemaValidationBulkEditPerOperationSettingsBodyValueMitigationAction > > , T :: Error : :: std :: fmt :: Display ,{
                self.mitigation_action = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mitigation_action: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SchemaValidationBulkEditPerOperationSettingsBodyValue>
            for super::SchemaValidationBulkEditPerOperationSettingsBodyValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SchemaValidationBulkEditPerOperationSettingsBodyValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mitigation_action: value.mitigation_action?,
                })
            }
        }

        impl ::std::convert::From<super::SchemaValidationBulkEditPerOperationSettingsBodyValue>
            for SchemaValidationBulkEditPerOperationSettingsBodyValue
        {
            fn from(value: super::SchemaValidationBulkEditPerOperationSettingsBodyValue) -> Self {
                Self {
                    mitigation_action: Ok(value.mitigation_action),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SchemaValidationBulkEditPerOperationSettingsBodyValueMitigationAction {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "log")]
        Log,
        #[serde(rename = "block")]
        Block,
    }

    impl ::std::fmt::Display for SchemaValidationBulkEditPerOperationSettingsBodyValueMitigationAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::None => f.write_str("none"),
                Self::Log => f.write_str("log"),
                Self::Block => f.write_str("block"),
            }
        }
    }

    impl ::std::str::FromStr for SchemaValidationBulkEditPerOperationSettingsBodyValueMitigationAction {
        type Err = crate::schema::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            match value {
                "none" => Ok(Self::None),
                "log" => Ok(Self::Log),
                "block" => Ok(Self::Block),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SchemaValidationCreateSchemaBody {
            kind: ::std::result::Result<
                super::SchemaValidationCreateSchemaBodyKind,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<::std::string::String, ::std::string::String>,
            validation_enabled: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SchemaValidationCreateSchemaBody {
            fn default() -> Self {
                Self {
                    kind: Err("no value supplied for kind".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    source: Err("no value supplied for source".to_string()),
                    validation_enabled: Err("no value supplied for validation_enabled".to_string()),
                }
            }
        }

        impl SchemaValidationCreateSchemaBody {
            pub fn kind<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SchemaValidationCreateSchemaBodyKind>,
                T::Error: ::std::fmt::Display,
            {
                self.kind = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kind: {e}"));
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
            pub fn validation_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.validation_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for validation_enabled: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SchemaValidationCreateSchemaBody>
            for super::SchemaValidationCreateSchemaBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SchemaValidationCreateSchemaBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    kind: value.kind?,
                    name: value.name?,
                    source: value.source?,
                    validation_enabled: value.validation_enabled?,
                })
            }
        }

        impl ::std::convert::From<super::SchemaValidationCreateSchemaBody>
            for SchemaValidationCreateSchemaBody
        {
            fn from(value: super::SchemaValidationCreateSchemaBody) -> Self {
                Self {
                    kind: Ok(value.kind),
                    name: Ok(value.name),
                    source: Ok(value.source),
                    validation_enabled: Ok(value.validation_enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SchemaValidationCreateSchemaBodyKind {
        #[serde(rename = "openapi_v3")]
        OpenapiV3,
    }

    impl ::std::fmt::Display for SchemaValidationCreateSchemaBodyKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OpenapiV3 => f.write_str("openapi_v3"),
            }
        }
    }

    impl ::std::str::FromStr for SchemaValidationCreateSchemaBodyKind {
        type Err = crate::schema::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            match value {
                "openapi_v3" => Ok(Self::OpenapiV3),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SchemaValidationCreateSchemaBodyKind {
        type Error = crate::schema::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SchemaValidationCreateSchemaBodyKind {
        type Error = crate::schema::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SchemaValidationCreateSchemaBodyKind {
        type Error = crate::schema::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SchemaValidationEditSchemaBody {
            validation_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for SchemaValidationEditSchemaBody {
            fn default() -> Self {
                Self {
                    validation_enabled: Ok(Default::default()),
                }
            }
        }

        impl SchemaValidationEditSchemaBody {
            pub fn validation_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.validation_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for validation_enabled: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SchemaValidationEditSchemaBody>
            for super::SchemaValidationEditSchemaBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SchemaValidationEditSchemaBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    validation_enabled: value.validation_enabled?,
                })
            }
        }

        impl ::std::convert::From<super::SchemaValidationEditSchemaBody>
            for SchemaValidationEditSchemaBody
        {
            fn from(value: super::SchemaValidationEditSchemaBody) -> Self {
                Self {
                    validation_enabled: Ok(value.validation_enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SchemaValidationExtractOperationsFromSchemaFeatureItem {
        #[serde(rename = "thresholds")]
        Thresholds,
        #[serde(rename = "parameter_schemas")]
        ParameterSchemas,
        #[serde(rename = "schema_info")]
        SchemaInfo,
    }

    impl ::std::fmt::Display for SchemaValidationExtractOperationsFromSchemaFeatureItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Thresholds => f.write_str("thresholds"),
                Self::ParameterSchemas => f.write_str("parameter_schemas"),
                Self::SchemaInfo => f.write_str("schema_info"),
            }
        }
    }

    impl ::std::str::FromStr for SchemaValidationExtractOperationsFromSchemaFeatureItem {
        type Err = crate::schema::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            match value {
                "thresholds" => Ok(Self::Thresholds),
                "parameter_schemas" => Ok(Self::ParameterSchemas),
                "schema_info" => Ok(Self::SchemaInfo),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SchemaValidationExtractOperationsFromSchemaFeatureItem {
        type Error = crate::schema::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SchemaValidationUpdatePerOperationSettingBody {
            mitigation_action: ::std::result::Result<
                ::std::option::Option<
                    super::SchemaValidationUpdatePerOperationSettingBodyMitigationAction,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SchemaValidationUpdatePerOperationSettingBody {
            fn default() -> Self {
                Self {
                    mitigation_action: Err("no value supplied for mitigation_action".to_string()),
                }
            }
        }

        impl SchemaValidationUpdatePerOperationSettingBody {
            pub fn mitigation_action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SchemaValidationUpdatePerOperationSettingBodyMitigationAction,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mitigation_action = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mitigation_action: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SchemaValidationUpdatePerOperationSettingBody>
            for super::SchemaValidationUpdatePerOperationSettingBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SchemaValidationUpdatePerOperationSettingBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mitigation_action: value.mitigation_action?,
                })
            }
        }

        impl ::std::convert::From<super::SchemaValidationUpdatePerOperationSettingBody>
            for SchemaValidationUpdatePerOperationSettingBody
        {
            fn from(value: super::SchemaValidationUpdatePerOperationSettingBody) -> Self {
                Self {
                    mitigation_action: Ok(value.mitigation_action),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SchemaValidationUpdatePerOperationSettingBodyMitigationAction {
        #[serde(rename = "log")]
        Log,
        #[serde(rename = "block")]
        Block,
        #[serde(rename = "none")]
        None,
    }

    impl ::std::fmt::Display for SchemaValidationUpdatePerOperationSettingBodyMitigationAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Log => f.write_str("log"),
                Self::Block => f.write_str("block"),
                Self::None => f.write_str("none"),
            }
        }
    }

    impl ::std::str::FromStr for SchemaValidationUpdatePerOperationSettingBodyMitigationAction {
        type Err = crate::schema::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            match value {
                "log" => Ok(Self::Log),
                "block" => Ok(Self::Block),
                "none" => Ok(Self::None),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SchemaValidationUpdateSettingsBody {
            validation_default_mitigation_action: ::std::result::Result<
                super::SchemaValidationUpdateSettingsBodyValidationDefaultMitigationAction,
                ::std::string::String,
            >,
            validation_override_mitigation_action: ::std::result::Result<
                ::std::option::Option<
                    super::SchemaValidationUpdateSettingsBodyValidationOverrideMitigationAction,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SchemaValidationUpdateSettingsBody {
            fn default() -> Self {
                Self {
                    validation_default_mitigation_action: Err(
                        "no value supplied for validation_default_mitigation_action".to_string(),
                    ),
                    validation_override_mitigation_action: Ok(Default::default()),
                }
            }
        }

        impl SchemaValidationUpdateSettingsBody {
            pub fn validation_default_mitigation_action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SchemaValidationUpdateSettingsBodyValidationDefaultMitigationAction,
                >,
                T::Error: ::std::fmt::Display,
            {
                self . validation_default_mitigation_action = value . try_into () . map_err (| e | format ! ("error converting supplied value for validation_default_mitigation_action: {e}")) ;
                self
            }
            pub fn validation_override_mitigation_action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SchemaValidationUpdateSettingsBodyValidationOverrideMitigationAction,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self . validation_override_mitigation_action = value . try_into () . map_err (| e | format ! ("error converting supplied value for validation_override_mitigation_action: {e}")) ;
                self
            }
        }

        impl ::std::convert::TryFrom<SchemaValidationUpdateSettingsBody>
            for super::SchemaValidationUpdateSettingsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SchemaValidationUpdateSettingsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    validation_default_mitigation_action: value
                        .validation_default_mitigation_action?,
                    validation_override_mitigation_action: value
                        .validation_override_mitigation_action?,
                })
            }
        }

        impl ::std::convert::From<super::SchemaValidationUpdateSettingsBody>
            for SchemaValidationUpdateSettingsBody
        {
            fn from(value: super::SchemaValidationUpdateSettingsBody) -> Self {
                Self {
                    validation_default_mitigation_action: Ok(
                        value.validation_default_mitigation_action
                    ),
                    validation_override_mitigation_action: Ok(
                        value.validation_override_mitigation_action
                    ),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SchemaValidationUpdateSettingsBodyValidationDefaultMitigationAction {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "log")]
        Log,
        #[serde(rename = "block")]
        Block,
    }

    impl ::std::fmt::Display for SchemaValidationUpdateSettingsBodyValidationDefaultMitigationAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::None => f.write_str("none"),
                Self::Log => f.write_str("log"),
                Self::Block => f.write_str("block"),
            }
        }
    }

    impl ::std::str::FromStr for SchemaValidationUpdateSettingsBodyValidationDefaultMitigationAction {
        type Err = crate::schema::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::schema::types::error::ConversionError> {
            match value {
                "none" => Ok(Self::None),
                "log" => Ok(Self::Log),
                "block" => Ok(Self::Block),
                _ => Err("invalid value".into()),
            }
        }
    }
