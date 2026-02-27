use crate::organizations::types::*;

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

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiProfile {
            business_address: ::std::result::Result<::std::string::String, ::std::string::String>,
            business_email: ::std::result::Result<::std::string::String, ::std::string::String>,
            business_name: ::std::result::Result<::std::string::String, ::std::string::String>,
            business_phone: ::std::result::Result<::std::string::String, ::std::string::String>,
            external_metadata: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiProfile {
            fn default() -> Self {
                Self {
                    business_address: Err("no value supplied for business_address".to_string()),
                    business_email: Err("no value supplied for business_email".to_string()),
                    business_name: Err("no value supplied for business_name".to_string()),
                    business_phone: Err("no value supplied for business_phone".to_string()),
                    external_metadata: Err("no value supplied for external_metadata".to_string()),
                }
            }
        }

        impl OrganizationsApiProfile {
            pub fn business_address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.business_address = value.try_into().map_err(|e| {
                    format!("error converting supplied value for business_address: {e}")
                });
                self
            }
            pub fn business_email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.business_email = value.try_into().map_err(|e| {
                    format!("error converting supplied value for business_email: {e}")
                });
                self
            }
            pub fn business_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.business_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for business_name: {e}"));
                self
            }
            pub fn business_phone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.business_phone = value.try_into().map_err(|e| {
                    format!("error converting supplied value for business_phone: {e}")
                });
                self
            }
            pub fn external_metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.external_metadata = value.try_into().map_err(|e| {
                    format!("error converting supplied value for external_metadata: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiProfile> for super::OrganizationsApiProfile {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiProfile,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    business_address: value.business_address?,
                    business_email: value.business_email?,
                    business_name: value.business_name?,
                    business_phone: value.business_phone?,
                    external_metadata: value.external_metadata?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiProfile> for OrganizationsApiProfile {
            fn from(value: super::OrganizationsApiProfile) -> Self {
                Self {
                    business_address: Ok(value.business_address),
                    business_email: Ok(value.business_email),
                    business_name: Ok(value.business_name),
                    business_phone: Ok(value.business_phone),
                    external_metadata: Ok(value.external_metadata),
                }
            }
        }
