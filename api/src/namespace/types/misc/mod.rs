use crate::namespace::types::*;

        #[derive(Clone, Debug)]
        pub struct NamespaceWorkerCreateBody {
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for NamespaceWorkerCreateBody {
            fn default() -> Self {
                Self {
                    name: Ok(Default::default()),
                }
            }
        }

        impl NamespaceWorkerCreateBody {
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
        }

        impl ::std::convert::TryFrom<NamespaceWorkerCreateBody> for super::NamespaceWorkerCreateBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NamespaceWorkerCreateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { name: value.name? })
            }
        }

        impl ::std::convert::From<super::NamespaceWorkerCreateBody> for NamespaceWorkerCreateBody {
            fn from(value: super::NamespaceWorkerCreateBody) -> Self {
                Self {
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NamespaceWorkerPatchNamespaceBody {
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            trusted_workers: ::std::result::Result<
                ::std::option::Option<super::WorkersTrustedWorkers>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for NamespaceWorkerPatchNamespaceBody {
            fn default() -> Self {
                Self {
                    name: Ok(Default::default()),
                    trusted_workers: Ok(Default::default()),
                }
            }
        }

        impl NamespaceWorkerPatchNamespaceBody {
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
            pub fn trusted_workers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WorkersTrustedWorkers>>,
                T::Error: ::std::fmt::Display,
            {
                self.trusted_workers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for trusted_workers: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<NamespaceWorkerPatchNamespaceBody>
            for super::NamespaceWorkerPatchNamespaceBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NamespaceWorkerPatchNamespaceBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    trusted_workers: value.trusted_workers?,
                })
            }
        }

        impl ::std::convert::From<super::NamespaceWorkerPatchNamespaceBody>
            for NamespaceWorkerPatchNamespaceBody
        {
            fn from(value: super::NamespaceWorkerPatchNamespaceBody) -> Self {
                Self {
                    name: Ok(value.name),
                    trusted_workers: Ok(value.trusted_workers),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NamespaceWorkerPatchScriptSettingsBody {
            settings: ::std::result::Result<
                ::std::option::Option<super::WorkersScriptAndVersionSettingsItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for NamespaceWorkerPatchScriptSettingsBody {
            fn default() -> Self {
                Self {
                    settings: Ok(Default::default()),
                }
            }
        }

        impl NamespaceWorkerPatchScriptSettingsBody {
            pub fn settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WorkersScriptAndVersionSettingsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.settings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for settings: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<NamespaceWorkerPatchScriptSettingsBody>
            for super::NamespaceWorkerPatchScriptSettingsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NamespaceWorkerPatchScriptSettingsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    settings: value.settings?,
                })
            }
        }

        impl ::std::convert::From<super::NamespaceWorkerPatchScriptSettingsBody>
            for NamespaceWorkerPatchScriptSettingsBody
        {
            fn from(value: super::NamespaceWorkerPatchScriptSettingsBody) -> Self {
                Self {
                    settings: Ok(value.settings),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NamespaceWorkerPutNamespaceBody {
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            trusted_workers: ::std::result::Result<
                ::std::option::Option<super::WorkersTrustedWorkers>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for NamespaceWorkerPutNamespaceBody {
            fn default() -> Self {
                Self {
                    name: Ok(Default::default()),
                    trusted_workers: Ok(Default::default()),
                }
            }
        }

        impl NamespaceWorkerPutNamespaceBody {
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
            pub fn trusted_workers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WorkersTrustedWorkers>>,
                T::Error: ::std::fmt::Display,
            {
                self.trusted_workers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for trusted_workers: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<NamespaceWorkerPutNamespaceBody>
            for super::NamespaceWorkerPutNamespaceBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NamespaceWorkerPutNamespaceBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    trusted_workers: value.trusted_workers?,
                })
            }
        }

        impl ::std::convert::From<super::NamespaceWorkerPutNamespaceBody>
            for NamespaceWorkerPutNamespaceBody
        {
            fn from(value: super::NamespaceWorkerPutNamespaceBody) -> Self {
                Self {
                    name: Ok(value.name),
                    trusted_workers: Ok(value.trusted_workers),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NamespaceWorkerPutScriptContentBody {
            files: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            metadata: ::std::result::Result<
                super::NamespaceWorkerPutScriptContentBodyMetadata,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for NamespaceWorkerPutScriptContentBody {
            fn default() -> Self {
                Self {
                    files: Ok(Default::default()),
                    metadata: Err("no value supplied for metadata".to_string()),
                }
            }
        }

        impl NamespaceWorkerPutScriptContentBody {
            pub fn files<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.files = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for files: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::NamespaceWorkerPutScriptContentBodyMetadata>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<NamespaceWorkerPutScriptContentBody>
            for super::NamespaceWorkerPutScriptContentBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NamespaceWorkerPutScriptContentBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    files: value.files?,
                    metadata: value.metadata?,
                })
            }
        }

        impl ::std::convert::From<super::NamespaceWorkerPutScriptContentBody>
            for NamespaceWorkerPutScriptContentBody
        {
            fn from(value: super::NamespaceWorkerPutScriptContentBody) -> Self {
                Self {
                    files: Ok(value.files),
                    metadata: Ok(value.metadata),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NamespaceWorkerPutScriptContentBodyMetadata {
            body_part: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            main_module: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for NamespaceWorkerPutScriptContentBodyMetadata {
            fn default() -> Self {
                Self {
                    body_part: Ok(Default::default()),
                    main_module: Ok(Default::default()),
                }
            }
        }

        impl NamespaceWorkerPutScriptContentBodyMetadata {
            pub fn body_part<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body_part = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for body_part: {e}"));
                self
            }
            pub fn main_module<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.main_module = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for main_module: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<NamespaceWorkerPutScriptContentBodyMetadata>
            for super::NamespaceWorkerPutScriptContentBodyMetadata
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NamespaceWorkerPutScriptContentBodyMetadata,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    body_part: value.body_part?,
                    main_module: value.main_module?,
                })
            }
        }

        impl ::std::convert::From<super::NamespaceWorkerPutScriptContentBodyMetadata>
            for NamespaceWorkerPutScriptContentBodyMetadata
        {
            fn from(value: super::NamespaceWorkerPutScriptContentBodyMetadata) -> Self {
                Self {
                    body_part: Ok(value.body_part),
                    main_module: Ok(value.main_module),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum NamespaceWorkerScriptUploadWorkerModuleBindingsInherit {
        #[serde(rename = "strict")]
        Strict,
    }

    impl ::std::fmt::Display for NamespaceWorkerScriptUploadWorkerModuleBindingsInherit {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Strict => f.write_str("strict"),
            }
        }
    }

    impl ::std::str::FromStr for NamespaceWorkerScriptUploadWorkerModuleBindingsInherit {
        type Err = crate::namespace::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::namespace::types::error::ConversionError> {
            match value {
                "strict" => Ok(Self::Strict),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for NamespaceWorkerScriptUploadWorkerModuleBindingsInherit {
        type Error = crate::namespace::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::namespace::types::error::ConversionError> {
            value.parse()
        }
    }
