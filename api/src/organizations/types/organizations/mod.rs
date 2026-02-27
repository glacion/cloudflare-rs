use crate::organizations::types::*;

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiOrganization {
            create_time: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::OrganizationsApiOrganizationId, ::std::string::String>,
            meta: ::std::result::Result<
                super::OrganizationsApiOrganizationMeta,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            parent: ::std::result::Result<
                ::std::option::Option<super::OrganizationsApiOrganizationParent>,
                ::std::string::String,
            >,
            profile: ::std::result::Result<
                ::std::option::Option<super::OrganizationsApiProfile>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiOrganization {
            fn default() -> Self {
                Self {
                    create_time: Err("no value supplied for create_time".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    meta: Err("no value supplied for meta".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    parent: Ok(Default::default()),
                    profile: Ok(Default::default()),
                }
            }
        }

        impl OrganizationsApiOrganization {
            pub fn create_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.create_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for create_time: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiOrganizationId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn meta<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiOrganizationMeta>,
                T::Error: ::std::fmt::Display,
            {
                self.meta = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for meta: {e}"));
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
            pub fn parent<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::OrganizationsApiOrganizationParent>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.parent = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for parent: {e}"));
                self
            }
            pub fn profile<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::OrganizationsApiProfile>>,
                T::Error: ::std::fmt::Display,
            {
                self.profile = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for profile: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiOrganization> for super::OrganizationsApiOrganization {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiOrganization,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    create_time: value.create_time?,
                    id: value.id?,
                    meta: value.meta?,
                    name: value.name?,
                    parent: value.parent?,
                    profile: value.profile?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiOrganization> for OrganizationsApiOrganization {
            fn from(value: super::OrganizationsApiOrganization) -> Self {
                Self {
                    create_time: Ok(value.create_time),
                    id: Ok(value.id),
                    meta: Ok(value.meta),
                    name: Ok(value.name),
                    parent: Ok(value.parent),
                    profile: Ok(value.profile),
                }
            }
        }

    ///`OrganizationsApiOrganizationId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Organization ID",
    ///  "examples": [
    ///    "a7b9c3d2e8f4g1h5i6j0k9l2m3n7o4p8"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[a-f0-9]{32}$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct OrganizationsApiOrganizationId(::std::string::String);

    impl ::std::ops::Deref for OrganizationsApiOrganizationId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<OrganizationsApiOrganizationId> for ::std::string::String {
        fn from(value: OrganizationsApiOrganizationId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for OrganizationsApiOrganizationId {
        type Err = crate::organizations::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-f0-9]{32}$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-f0-9]{32}$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for OrganizationsApiOrganizationId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiOrganizationId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiOrganizationId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for OrganizationsApiOrganizationId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::organizations::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

mod by;

pub use by::*;
