use crate::mconn::types::*;

    ///Account identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Account identifier",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct MconnAccountId(::std::string::String);

    impl ::std::ops::Deref for MconnAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAccountId> for ::std::string::String {
        fn from(value: MconnAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for MconnAccountId {
        type Err = crate::mconn::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for MconnAccountId {
        type Error = crate::mconn::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for MconnAccountId {
        type Error = crate::mconn::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for MconnAccountId {
        type Error = crate::mconn::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for MconnAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mconn::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohort {
            desired_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminCohort {
            fn default() -> Self {
                Self {
                    desired_version: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl MconnAdminCohort {
            pub fn desired_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.desired_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for desired_version: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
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

        impl ::std::convert::TryFrom<MconnAdminCohort> for super::MconnAdminCohort {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohort,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    desired_version: value.desired_version?,
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohort> for MconnAdminCohort {
            fn from(value: super::MconnAdminCohort) -> Self {
                Self {
                    desired_version: Ok(value.desired_version),
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

    ///`MconnAdminCohortCreateRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_cohort_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminCohortCreateRequest(pub MconnAdminCohortFields);

    impl ::std::ops::Deref for MconnAdminCohortCreateRequest {
        type Target = MconnAdminCohortFields;
        fn deref(&self) -> &MconnAdminCohortFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminCohortCreateRequest> for MconnAdminCohortFields {
        fn from(value: MconnAdminCohortCreateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminCohortFields> for MconnAdminCohortCreateRequest {
        fn from(value: MconnAdminCohortFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohortCreateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminCohort, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminCohortCreateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminCohortCreateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminCohort>,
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

        impl ::std::convert::TryFrom<MconnAdminCohortCreateResponse>
            for super::MconnAdminCohortCreateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohortCreateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohortCreateResponse>
            for MconnAdminCohortCreateResponse
        {
            fn from(value: super::MconnAdminCohortCreateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohortDeleteResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminCohort, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminCohortDeleteResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminCohortDeleteResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminCohort>,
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

        impl ::std::convert::TryFrom<MconnAdminCohortDeleteResponse>
            for super::MconnAdminCohortDeleteResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohortDeleteResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohortDeleteResponse>
            for MconnAdminCohortDeleteResponse
        {
            fn from(value: super::MconnAdminCohortDeleteResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohortFetchResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminCohort, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminCohortFetchResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminCohortFetchResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminCohort>,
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

        impl ::std::convert::TryFrom<MconnAdminCohortFetchResponse>
            for super::MconnAdminCohortFetchResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohortFetchResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohortFetchResponse> for MconnAdminCohortFetchResponse {
            fn from(value: super::MconnAdminCohortFetchResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohortFields {
            desired_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminCohortFields {
            fn default() -> Self {
                Self {
                    desired_version: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl MconnAdminCohortFields {
            pub fn desired_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.desired_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for desired_version: {e}")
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
        }

        impl ::std::convert::TryFrom<MconnAdminCohortFields> for super::MconnAdminCohortFields {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohortFields,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    desired_version: value.desired_version?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohortFields> for MconnAdminCohortFields {
            fn from(value: super::MconnAdminCohortFields) -> Self {
                Self {
                    desired_version: Ok(value.desired_version),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohortListResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnAdminCohort>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminCohortListResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminCohortListResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnAdminCohort>>,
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

        impl ::std::convert::TryFrom<MconnAdminCohortListResponse> for super::MconnAdminCohortListResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohortListResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohortListResponse> for MconnAdminCohortListResponse {
            fn from(value: super::MconnAdminCohortListResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnAdminCohortReplaceRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_cohort_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminCohortReplaceRequest(pub MconnAdminCohortFields);

    impl ::std::ops::Deref for MconnAdminCohortReplaceRequest {
        type Target = MconnAdminCohortFields;
        fn deref(&self) -> &MconnAdminCohortFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminCohortReplaceRequest> for MconnAdminCohortFields {
        fn from(value: MconnAdminCohortReplaceRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminCohortFields> for MconnAdminCohortReplaceRequest {
        fn from(value: MconnAdminCohortFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohortReplaceResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminCohort, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminCohortReplaceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminCohortReplaceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminCohort>,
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

        impl ::std::convert::TryFrom<MconnAdminCohortReplaceResponse>
            for super::MconnAdminCohortReplaceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohortReplaceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohortReplaceResponse>
            for MconnAdminCohortReplaceResponse
        {
            fn from(value: super::MconnAdminCohortReplaceResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnAdminCohortUpdateRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_cohort_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminCohortUpdateRequest(pub MconnAdminCohortFields);

    impl ::std::ops::Deref for MconnAdminCohortUpdateRequest {
        type Target = MconnAdminCohortFields;
        fn deref(&self) -> &MconnAdminCohortFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminCohortUpdateRequest> for MconnAdminCohortFields {
        fn from(value: MconnAdminCohortUpdateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminCohortFields> for MconnAdminCohortUpdateRequest {
        fn from(value: MconnAdminCohortFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminCohortUpdateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminCohort, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminCohortUpdateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminCohortUpdateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminCohort>,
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

        impl ::std::convert::TryFrom<MconnAdminCohortUpdateResponse>
            for super::MconnAdminCohortUpdateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminCohortUpdateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminCohortUpdateResponse>
            for MconnAdminCohortUpdateResponse
        {
            fn from(value: super::MconnAdminCohortUpdateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnector {
            account_id: ::std::result::Result<super::MconnAccountId, ::std::string::String>,
            activated: ::std::result::Result<bool, ::std::string::String>,
            cloudflared_tunnel_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            cloudflared_tunnel_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            cohort_id: ::std::result::Result<
                ::std::option::Option<super::MconnUuid>,
                ::std::string::String,
            >,
            desired_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            device_id: ::std::result::Result<
                ::std::option::Option<super::MconnUuid>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            interrupt_window_duration_hours: ::std::result::Result<f64, ::std::string::String>,
            interrupt_window_hour_of_day: ::std::result::Result<f64, ::std::string::String>,
            last_heartbeat: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_seen_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_updated: ::std::result::Result<::std::string::String, ::std::string::String>,
            notes: ::std::result::Result<::std::string::String, ::std::string::String>,
            timezone: ::std::result::Result<::std::string::String, ::std::string::String>,
            upgrade_asap: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnector {
            fn default() -> Self {
                Self {
                    account_id: Err("no value supplied for account_id".to_string()),
                    activated: Err("no value supplied for activated".to_string()),
                    cloudflared_tunnel_id: Ok(Default::default()),
                    cloudflared_tunnel_token: Ok(Default::default()),
                    cohort_id: Ok(Default::default()),
                    desired_version: Ok(Default::default()),
                    device_id: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    interrupt_window_duration_hours: Err(
                        "no value supplied for interrupt_window_duration_hours".to_string(),
                    ),
                    interrupt_window_hour_of_day: Err(
                        "no value supplied for interrupt_window_hour_of_day".to_string(),
                    ),
                    last_heartbeat: Ok(Default::default()),
                    last_seen_version: Ok(Default::default()),
                    last_updated: Err("no value supplied for last_updated".to_string()),
                    notes: Err("no value supplied for notes".to_string()),
                    timezone: Err("no value supplied for timezone".to_string()),
                    upgrade_asap: Err("no value supplied for upgrade_asap".to_string()),
                }
            }
        }

        impl MconnAdminConnector {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAccountId>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn cloudflared_tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cloudflared_tunnel_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cloudflared_tunnel_id: {e}")
                });
                self
            }
            pub fn cloudflared_tunnel_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cloudflared_tunnel_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cloudflared_tunnel_token: {e}")
                });
                self
            }
            pub fn cohort_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.cohort_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cohort_id: {e}"));
                self
            }
            pub fn desired_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.desired_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for desired_version: {e}")
                });
                self
            }
            pub fn device_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.device_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device_id: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn interrupt_window_duration_hours<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_duration_hours = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for interrupt_window_duration_hours: {e}"
                    )
                });
                self
            }
            pub fn interrupt_window_hour_of_day<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_hour_of_day = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interrupt_window_hour_of_day: {e}")
                });
                self
            }
            pub fn last_heartbeat<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_heartbeat = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_heartbeat: {e}")
                });
                self
            }
            pub fn last_seen_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_seen_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_seen_version: {e}")
                });
                self
            }
            pub fn last_updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.last_updated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_updated: {e}"));
                self
            }
            pub fn notes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.notes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for notes: {e}"));
                self
            }
            pub fn timezone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.timezone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timezone: {e}"));
                self
            }
            pub fn upgrade_asap<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.upgrade_asap = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for upgrade_asap: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminConnector> for super::MconnAdminConnector {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnector,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                    activated: value.activated?,
                    cloudflared_tunnel_id: value.cloudflared_tunnel_id?,
                    cloudflared_tunnel_token: value.cloudflared_tunnel_token?,
                    cohort_id: value.cohort_id?,
                    desired_version: value.desired_version?,
                    device_id: value.device_id?,
                    id: value.id?,
                    interrupt_window_duration_hours: value.interrupt_window_duration_hours?,
                    interrupt_window_hour_of_day: value.interrupt_window_hour_of_day?,
                    last_heartbeat: value.last_heartbeat?,
                    last_seen_version: value.last_seen_version?,
                    last_updated: value.last_updated?,
                    notes: value.notes?,
                    timezone: value.timezone?,
                    upgrade_asap: value.upgrade_asap?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnector> for MconnAdminConnector {
            fn from(value: super::MconnAdminConnector) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                    activated: Ok(value.activated),
                    cloudflared_tunnel_id: Ok(value.cloudflared_tunnel_id),
                    cloudflared_tunnel_token: Ok(value.cloudflared_tunnel_token),
                    cohort_id: Ok(value.cohort_id),
                    desired_version: Ok(value.desired_version),
                    device_id: Ok(value.device_id),
                    id: Ok(value.id),
                    interrupt_window_duration_hours: Ok(value.interrupt_window_duration_hours),
                    interrupt_window_hour_of_day: Ok(value.interrupt_window_hour_of_day),
                    last_heartbeat: Ok(value.last_heartbeat),
                    last_seen_version: Ok(value.last_seen_version),
                    last_updated: Ok(value.last_updated),
                    notes: Ok(value.notes),
                    timezone: Ok(value.timezone),
                    upgrade_asap: Ok(value.upgrade_asap),
                }
            }
        }

    ///`MconnAdminConnectorCreateRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_connector_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminConnectorCreateRequest(pub MconnAdminConnectorFields);

    impl ::std::ops::Deref for MconnAdminConnectorCreateRequest {
        type Target = MconnAdminConnectorFields;
        fn deref(&self) -> &MconnAdminConnectorFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminConnectorCreateRequest> for MconnAdminConnectorFields {
        fn from(value: MconnAdminConnectorCreateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminConnectorFields> for MconnAdminConnectorCreateRequest {
        fn from(value: MconnAdminConnectorFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnectorCreateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnectorCreateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminConnectorCreateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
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

        impl ::std::convert::TryFrom<MconnAdminConnectorCreateResponse>
            for super::MconnAdminConnectorCreateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnectorCreateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnectorCreateResponse>
            for MconnAdminConnectorCreateResponse
        {
            fn from(value: super::MconnAdminConnectorCreateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnectorDeleteResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnectorDeleteResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminConnectorDeleteResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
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

        impl ::std::convert::TryFrom<MconnAdminConnectorDeleteResponse>
            for super::MconnAdminConnectorDeleteResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnectorDeleteResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnectorDeleteResponse>
            for MconnAdminConnectorDeleteResponse
        {
            fn from(value: super::MconnAdminConnectorDeleteResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnectorFetchResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnectorFetchResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminConnectorFetchResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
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

        impl ::std::convert::TryFrom<MconnAdminConnectorFetchResponse>
            for super::MconnAdminConnectorFetchResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnectorFetchResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnectorFetchResponse>
            for MconnAdminConnectorFetchResponse
        {
            fn from(value: super::MconnAdminConnectorFetchResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnectorFields {
            account_id: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            activated: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            cloudflared_tunnel_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            cloudflared_tunnel_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            cohort_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            desired_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            device_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            interrupt_window_duration_hours:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            interrupt_window_hour_of_day:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            last_heartbeat: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_seen_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_updated: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            notes: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            timezone: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            upgrade_asap: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnectorFields {
            fn default() -> Self {
                Self {
                    account_id: Ok(Default::default()),
                    activated: Ok(Default::default()),
                    cloudflared_tunnel_id: Ok(Default::default()),
                    cloudflared_tunnel_token: Ok(Default::default()),
                    cohort_id: Ok(Default::default()),
                    desired_version: Ok(Default::default()),
                    device_id: Ok(Default::default()),
                    interrupt_window_duration_hours: Ok(Default::default()),
                    interrupt_window_hour_of_day: Ok(Default::default()),
                    last_heartbeat: Ok(Default::default()),
                    last_seen_version: Ok(Default::default()),
                    last_updated: Ok(Default::default()),
                    notes: Ok(Default::default()),
                    timezone: Ok(Default::default()),
                    upgrade_asap: Ok(Default::default()),
                }
            }
        }

        impl MconnAdminConnectorFields {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn cloudflared_tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cloudflared_tunnel_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cloudflared_tunnel_id: {e}")
                });
                self
            }
            pub fn cloudflared_tunnel_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cloudflared_tunnel_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cloudflared_tunnel_token: {e}")
                });
                self
            }
            pub fn cohort_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cohort_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cohort_id: {e}"));
                self
            }
            pub fn desired_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.desired_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for desired_version: {e}")
                });
                self
            }
            pub fn device_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.device_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device_id: {e}"));
                self
            }
            pub fn interrupt_window_duration_hours<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_duration_hours = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for interrupt_window_duration_hours: {e}"
                    )
                });
                self
            }
            pub fn interrupt_window_hour_of_day<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_hour_of_day = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interrupt_window_hour_of_day: {e}")
                });
                self
            }
            pub fn last_heartbeat<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_heartbeat = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_heartbeat: {e}")
                });
                self
            }
            pub fn last_seen_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_seen_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_seen_version: {e}")
                });
                self
            }
            pub fn last_updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_updated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_updated: {e}"));
                self
            }
            pub fn notes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.notes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for notes: {e}"));
                self
            }
            pub fn timezone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.timezone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timezone: {e}"));
                self
            }
            pub fn upgrade_asap<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.upgrade_asap = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for upgrade_asap: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminConnectorFields> for super::MconnAdminConnectorFields {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnectorFields,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                    activated: value.activated?,
                    cloudflared_tunnel_id: value.cloudflared_tunnel_id?,
                    cloudflared_tunnel_token: value.cloudflared_tunnel_token?,
                    cohort_id: value.cohort_id?,
                    desired_version: value.desired_version?,
                    device_id: value.device_id?,
                    interrupt_window_duration_hours: value.interrupt_window_duration_hours?,
                    interrupt_window_hour_of_day: value.interrupt_window_hour_of_day?,
                    last_heartbeat: value.last_heartbeat?,
                    last_seen_version: value.last_seen_version?,
                    last_updated: value.last_updated?,
                    notes: value.notes?,
                    timezone: value.timezone?,
                    upgrade_asap: value.upgrade_asap?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnectorFields> for MconnAdminConnectorFields {
            fn from(value: super::MconnAdminConnectorFields) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                    activated: Ok(value.activated),
                    cloudflared_tunnel_id: Ok(value.cloudflared_tunnel_id),
                    cloudflared_tunnel_token: Ok(value.cloudflared_tunnel_token),
                    cohort_id: Ok(value.cohort_id),
                    desired_version: Ok(value.desired_version),
                    device_id: Ok(value.device_id),
                    interrupt_window_duration_hours: Ok(value.interrupt_window_duration_hours),
                    interrupt_window_hour_of_day: Ok(value.interrupt_window_hour_of_day),
                    last_heartbeat: Ok(value.last_heartbeat),
                    last_seen_version: Ok(value.last_seen_version),
                    last_updated: Ok(value.last_updated),
                    notes: Ok(value.notes),
                    timezone: Ok(value.timezone),
                    upgrade_asap: Ok(value.upgrade_asap),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnectorListResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnAdminConnector>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnectorListResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminConnectorListResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnAdminConnector>>,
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

        impl ::std::convert::TryFrom<MconnAdminConnectorListResponse>
            for super::MconnAdminConnectorListResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnectorListResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnectorListResponse>
            for MconnAdminConnectorListResponse
        {
            fn from(value: super::MconnAdminConnectorListResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnAdminConnectorReplaceRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_connector_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminConnectorReplaceRequest(pub MconnAdminConnectorFields);

    impl ::std::ops::Deref for MconnAdminConnectorReplaceRequest {
        type Target = MconnAdminConnectorFields;
        fn deref(&self) -> &MconnAdminConnectorFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminConnectorReplaceRequest> for MconnAdminConnectorFields {
        fn from(value: MconnAdminConnectorReplaceRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminConnectorFields> for MconnAdminConnectorReplaceRequest {
        fn from(value: MconnAdminConnectorFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnectorReplaceResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnectorReplaceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminConnectorReplaceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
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

        impl ::std::convert::TryFrom<MconnAdminConnectorReplaceResponse>
            for super::MconnAdminConnectorReplaceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnectorReplaceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnectorReplaceResponse>
            for MconnAdminConnectorReplaceResponse
        {
            fn from(value: super::MconnAdminConnectorReplaceResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnAdminConnectorUpdateRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_connector_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminConnectorUpdateRequest(pub MconnAdminConnectorFields);

    impl ::std::ops::Deref for MconnAdminConnectorUpdateRequest {
        type Target = MconnAdminConnectorFields;
        fn deref(&self) -> &MconnAdminConnectorFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminConnectorUpdateRequest> for MconnAdminConnectorFields {
        fn from(value: MconnAdminConnectorUpdateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminConnectorFields> for MconnAdminConnectorUpdateRequest {
        fn from(value: MconnAdminConnectorFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminConnectorUpdateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminConnectorUpdateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminConnectorUpdateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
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

        impl ::std::convert::TryFrom<MconnAdminConnectorUpdateResponse>
            for super::MconnAdminConnectorUpdateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminConnectorUpdateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminConnectorUpdateResponse>
            for MconnAdminConnectorUpdateResponse
        {
            fn from(value: super::MconnAdminConnectorUpdateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDevice {
            crypt_key: ::std::result::Result<::std::string::String, ::std::string::String>,
            crypt_key_rotation_finished_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            crypt_key_rotation_output: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            crypt_key_rotation_started_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            crypt_key_rotation_status_code:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            device_type: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ek_cert: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            imaged_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_crypt_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_updated: ::std::result::Result<::std::string::String, ::std::string::String>,
            metadata: ::std::result::Result<::std::string::String, ::std::string::String>,
            pki_rotation_finished_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pki_rotation_output: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pki_rotation_started_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pki_rotation_status_code:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            serial_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminDevice {
            fn default() -> Self {
                Self {
                    crypt_key: Err("no value supplied for crypt_key".to_string()),
                    crypt_key_rotation_finished_at: Ok(Default::default()),
                    crypt_key_rotation_output: Ok(Default::default()),
                    crypt_key_rotation_started_at: Ok(Default::default()),
                    crypt_key_rotation_status_code: Ok(Default::default()),
                    device_type: Ok(Default::default()),
                    ek_cert: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    imaged_at: Ok(Default::default()),
                    last_crypt_key: Ok(Default::default()),
                    last_updated: Err("no value supplied for last_updated".to_string()),
                    metadata: Err("no value supplied for metadata".to_string()),
                    pki_rotation_finished_at: Ok(Default::default()),
                    pki_rotation_output: Ok(Default::default()),
                    pki_rotation_started_at: Ok(Default::default()),
                    pki_rotation_status_code: Ok(Default::default()),
                    serial_number: Ok(Default::default()),
                }
            }
        }

        impl MconnAdminDevice {
            pub fn crypt_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for crypt_key: {e}"));
                self
            }
            pub fn crypt_key_rotation_finished_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_finished_at = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for crypt_key_rotation_finished_at: {e}"
                    )
                });
                self
            }
            pub fn crypt_key_rotation_output<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_output = value.try_into().map_err(|e| {
                    format!("error converting supplied value for crypt_key_rotation_output: {e}")
                });
                self
            }
            pub fn crypt_key_rotation_started_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_started_at = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for crypt_key_rotation_started_at: {e}"
                    )
                });
                self
            }
            pub fn crypt_key_rotation_status_code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_status_code = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for crypt_key_rotation_status_code: {e}"
                    )
                });
                self
            }
            pub fn device_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.device_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device_type: {e}"));
                self
            }
            pub fn ek_cert<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ek_cert = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ek_cert: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn imaged_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.imaged_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for imaged_at: {e}"));
                self
            }
            pub fn last_crypt_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_crypt_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_crypt_key: {e}")
                });
                self
            }
            pub fn last_updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.last_updated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_updated: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn pki_rotation_finished_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_finished_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_finished_at: {e}")
                });
                self
            }
            pub fn pki_rotation_output<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_output = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_output: {e}")
                });
                self
            }
            pub fn pki_rotation_started_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_started_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_started_at: {e}")
                });
                self
            }
            pub fn pki_rotation_status_code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_status_code = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_status_code: {e}")
                });
                self
            }
            pub fn serial_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.serial_number = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for serial_number: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminDevice> for super::MconnAdminDevice {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDevice,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    crypt_key: value.crypt_key?,
                    crypt_key_rotation_finished_at: value.crypt_key_rotation_finished_at?,
                    crypt_key_rotation_output: value.crypt_key_rotation_output?,
                    crypt_key_rotation_started_at: value.crypt_key_rotation_started_at?,
                    crypt_key_rotation_status_code: value.crypt_key_rotation_status_code?,
                    device_type: value.device_type?,
                    ek_cert: value.ek_cert?,
                    id: value.id?,
                    imaged_at: value.imaged_at?,
                    last_crypt_key: value.last_crypt_key?,
                    last_updated: value.last_updated?,
                    metadata: value.metadata?,
                    pki_rotation_finished_at: value.pki_rotation_finished_at?,
                    pki_rotation_output: value.pki_rotation_output?,
                    pki_rotation_started_at: value.pki_rotation_started_at?,
                    pki_rotation_status_code: value.pki_rotation_status_code?,
                    serial_number: value.serial_number?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDevice> for MconnAdminDevice {
            fn from(value: super::MconnAdminDevice) -> Self {
                Self {
                    crypt_key: Ok(value.crypt_key),
                    crypt_key_rotation_finished_at: Ok(value.crypt_key_rotation_finished_at),
                    crypt_key_rotation_output: Ok(value.crypt_key_rotation_output),
                    crypt_key_rotation_started_at: Ok(value.crypt_key_rotation_started_at),
                    crypt_key_rotation_status_code: Ok(value.crypt_key_rotation_status_code),
                    device_type: Ok(value.device_type),
                    ek_cert: Ok(value.ek_cert),
                    id: Ok(value.id),
                    imaged_at: Ok(value.imaged_at),
                    last_crypt_key: Ok(value.last_crypt_key),
                    last_updated: Ok(value.last_updated),
                    metadata: Ok(value.metadata),
                    pki_rotation_finished_at: Ok(value.pki_rotation_finished_at),
                    pki_rotation_output: Ok(value.pki_rotation_output),
                    pki_rotation_started_at: Ok(value.pki_rotation_started_at),
                    pki_rotation_status_code: Ok(value.pki_rotation_status_code),
                    serial_number: Ok(value.serial_number),
                }
            }
        }

    ///`MconnAdminDeviceCreateRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_device_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminDeviceCreateRequest(pub MconnAdminDeviceFields);

    impl ::std::ops::Deref for MconnAdminDeviceCreateRequest {
        type Target = MconnAdminDeviceFields;
        fn deref(&self) -> &MconnAdminDeviceFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminDeviceCreateRequest> for MconnAdminDeviceFields {
        fn from(value: MconnAdminDeviceCreateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminDeviceFields> for MconnAdminDeviceCreateRequest {
        fn from(value: MconnAdminDeviceFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceCreateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminDevice, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceCreateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminDeviceCreateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminDevice>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceCreateResponse>
            for super::MconnAdminDeviceCreateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceCreateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceCreateResponse>
            for MconnAdminDeviceCreateResponse
        {
            fn from(value: super::MconnAdminDeviceCreateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceCredential {
            device_id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            provisioned_at: ::std::result::Result<::std::string::String, ::std::string::String>,
            type_: ::std::result::Result<::std::string::String, ::std::string::String>,
            value: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceCredential {
            fn default() -> Self {
                Self {
                    device_id: Err("no value supplied for device_id".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    provisioned_at: Err("no value supplied for provisioned_at".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl MconnAdminDeviceCredential {
            pub fn device_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.device_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device_id: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn provisioned_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.provisioned_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for provisioned_at: {e}")
                });
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceCredential> for super::MconnAdminDeviceCredential {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceCredential,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    device_id: value.device_id?,
                    id: value.id?,
                    provisioned_at: value.provisioned_at?,
                    type_: value.type_?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceCredential> for MconnAdminDeviceCredential {
            fn from(value: super::MconnAdminDeviceCredential) -> Self {
                Self {
                    device_id: Ok(value.device_id),
                    id: Ok(value.id),
                    provisioned_at: Ok(value.provisioned_at),
                    type_: Ok(value.type_),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceCredentialListResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnAdminDeviceCredential>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceCredentialListResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminDeviceCredentialListResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnAdminDeviceCredential>>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceCredentialListResponse>
            for super::MconnAdminDeviceCredentialListResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceCredentialListResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceCredentialListResponse>
            for MconnAdminDeviceCredentialListResponse
        {
            fn from(value: super::MconnAdminDeviceCredentialListResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceDeleteResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminDevice, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceDeleteResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminDeviceDeleteResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminDevice>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceDeleteResponse>
            for super::MconnAdminDeviceDeleteResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceDeleteResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceDeleteResponse>
            for MconnAdminDeviceDeleteResponse
        {
            fn from(value: super::MconnAdminDeviceDeleteResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceFetchResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminDevice, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceFetchResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminDeviceFetchResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminDevice>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceFetchResponse>
            for super::MconnAdminDeviceFetchResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceFetchResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceFetchResponse> for MconnAdminDeviceFetchResponse {
            fn from(value: super::MconnAdminDeviceFetchResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceFields {
            crypt_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            crypt_key_rotation_finished_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            crypt_key_rotation_output: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            crypt_key_rotation_started_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            crypt_key_rotation_status_code:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            device_type: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ek_cert: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            imaged_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_crypt_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_updated: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            metadata: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pki_rotation_finished_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pki_rotation_output: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pki_rotation_started_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pki_rotation_status_code:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            serial_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminDeviceFields {
            fn default() -> Self {
                Self {
                    crypt_key: Ok(Default::default()),
                    crypt_key_rotation_finished_at: Ok(Default::default()),
                    crypt_key_rotation_output: Ok(Default::default()),
                    crypt_key_rotation_started_at: Ok(Default::default()),
                    crypt_key_rotation_status_code: Ok(Default::default()),
                    device_type: Ok(Default::default()),
                    ek_cert: Ok(Default::default()),
                    imaged_at: Ok(Default::default()),
                    last_crypt_key: Ok(Default::default()),
                    last_updated: Ok(Default::default()),
                    metadata: Ok(Default::default()),
                    pki_rotation_finished_at: Ok(Default::default()),
                    pki_rotation_output: Ok(Default::default()),
                    pki_rotation_started_at: Ok(Default::default()),
                    pki_rotation_status_code: Ok(Default::default()),
                    serial_number: Ok(Default::default()),
                }
            }
        }

        impl MconnAdminDeviceFields {
            pub fn crypt_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for crypt_key: {e}"));
                self
            }
            pub fn crypt_key_rotation_finished_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_finished_at = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for crypt_key_rotation_finished_at: {e}"
                    )
                });
                self
            }
            pub fn crypt_key_rotation_output<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_output = value.try_into().map_err(|e| {
                    format!("error converting supplied value for crypt_key_rotation_output: {e}")
                });
                self
            }
            pub fn crypt_key_rotation_started_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_started_at = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for crypt_key_rotation_started_at: {e}"
                    )
                });
                self
            }
            pub fn crypt_key_rotation_status_code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_status_code = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for crypt_key_rotation_status_code: {e}"
                    )
                });
                self
            }
            pub fn device_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.device_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device_type: {e}"));
                self
            }
            pub fn ek_cert<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ek_cert = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ek_cert: {e}"));
                self
            }
            pub fn imaged_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.imaged_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for imaged_at: {e}"));
                self
            }
            pub fn last_crypt_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_crypt_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_crypt_key: {e}")
                });
                self
            }
            pub fn last_updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_updated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_updated: {e}"));
                self
            }
            pub fn metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metadata: {e}"));
                self
            }
            pub fn pki_rotation_finished_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_finished_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_finished_at: {e}")
                });
                self
            }
            pub fn pki_rotation_output<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_output = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_output: {e}")
                });
                self
            }
            pub fn pki_rotation_started_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_started_at = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_started_at: {e}")
                });
                self
            }
            pub fn pki_rotation_status_code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.pki_rotation_status_code = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pki_rotation_status_code: {e}")
                });
                self
            }
            pub fn serial_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.serial_number = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for serial_number: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminDeviceFields> for super::MconnAdminDeviceFields {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceFields,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    crypt_key: value.crypt_key?,
                    crypt_key_rotation_finished_at: value.crypt_key_rotation_finished_at?,
                    crypt_key_rotation_output: value.crypt_key_rotation_output?,
                    crypt_key_rotation_started_at: value.crypt_key_rotation_started_at?,
                    crypt_key_rotation_status_code: value.crypt_key_rotation_status_code?,
                    device_type: value.device_type?,
                    ek_cert: value.ek_cert?,
                    imaged_at: value.imaged_at?,
                    last_crypt_key: value.last_crypt_key?,
                    last_updated: value.last_updated?,
                    metadata: value.metadata?,
                    pki_rotation_finished_at: value.pki_rotation_finished_at?,
                    pki_rotation_output: value.pki_rotation_output?,
                    pki_rotation_started_at: value.pki_rotation_started_at?,
                    pki_rotation_status_code: value.pki_rotation_status_code?,
                    serial_number: value.serial_number?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceFields> for MconnAdminDeviceFields {
            fn from(value: super::MconnAdminDeviceFields) -> Self {
                Self {
                    crypt_key: Ok(value.crypt_key),
                    crypt_key_rotation_finished_at: Ok(value.crypt_key_rotation_finished_at),
                    crypt_key_rotation_output: Ok(value.crypt_key_rotation_output),
                    crypt_key_rotation_started_at: Ok(value.crypt_key_rotation_started_at),
                    crypt_key_rotation_status_code: Ok(value.crypt_key_rotation_status_code),
                    device_type: Ok(value.device_type),
                    ek_cert: Ok(value.ek_cert),
                    imaged_at: Ok(value.imaged_at),
                    last_crypt_key: Ok(value.last_crypt_key),
                    last_updated: Ok(value.last_updated),
                    metadata: Ok(value.metadata),
                    pki_rotation_finished_at: Ok(value.pki_rotation_finished_at),
                    pki_rotation_output: Ok(value.pki_rotation_output),
                    pki_rotation_started_at: Ok(value.pki_rotation_started_at),
                    pki_rotation_status_code: Ok(value.pki_rotation_status_code),
                    serial_number: Ok(value.serial_number),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceListResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnAdminDevice>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceListResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminDeviceListResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnAdminDevice>>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceListResponse> for super::MconnAdminDeviceListResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceListResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceListResponse> for MconnAdminDeviceListResponse {
            fn from(value: super::MconnAdminDeviceListResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnAdminDeviceReplaceRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_device_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminDeviceReplaceRequest(pub MconnAdminDeviceFields);

    impl ::std::ops::Deref for MconnAdminDeviceReplaceRequest {
        type Target = MconnAdminDeviceFields;
        fn deref(&self) -> &MconnAdminDeviceFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminDeviceReplaceRequest> for MconnAdminDeviceFields {
        fn from(value: MconnAdminDeviceReplaceRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminDeviceFields> for MconnAdminDeviceReplaceRequest {
        fn from(value: MconnAdminDeviceFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceReplaceResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminDevice, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceReplaceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminDeviceReplaceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminDevice>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceReplaceResponse>
            for super::MconnAdminDeviceReplaceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceReplaceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceReplaceResponse>
            for MconnAdminDeviceReplaceResponse
        {
            fn from(value: super::MconnAdminDeviceReplaceResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnAdminDeviceUpdateRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_admin_device_fields"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnAdminDeviceUpdateRequest(pub MconnAdminDeviceFields);

    impl ::std::ops::Deref for MconnAdminDeviceUpdateRequest {
        type Target = MconnAdminDeviceFields;
        fn deref(&self) -> &MconnAdminDeviceFields {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAdminDeviceUpdateRequest> for MconnAdminDeviceFields {
        fn from(value: MconnAdminDeviceUpdateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnAdminDeviceFields> for MconnAdminDeviceUpdateRequest {
        fn from(value: MconnAdminDeviceFields) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnAdminDeviceUpdateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminDevice, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminDeviceUpdateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminDeviceUpdateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminDevice>,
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

        impl ::std::convert::TryFrom<MconnAdminDeviceUpdateResponse>
            for super::MconnAdminDeviceUpdateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminDeviceUpdateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminDeviceUpdateResponse>
            for MconnAdminDeviceUpdateResponse
        {
            fn from(value: super::MconnAdminDeviceUpdateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminEventGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnRecordedEvent, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminEventGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminEventGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnRecordedEvent>,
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

        impl ::std::convert::TryFrom<MconnAdminEventGetSuccess> for super::MconnAdminEventGetSuccess {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminEventGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminEventGetSuccess> for MconnAdminEventGetSuccess {
            fn from(value: super::MconnAdminEventGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminEventsGetLatestResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            items: ::std::result::Result<
                ::std::vec::Vec<super::MconnRecordedEvent>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminEventsGetLatestResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnAdminEventsGetLatestResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnRecordedEvent>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminEventsGetLatestResult>
            for super::MconnAdminEventsGetLatestResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminEventsGetLatestResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminEventsGetLatestResult>
            for MconnAdminEventsGetLatestResult
        {
            fn from(value: super::MconnAdminEventsGetLatestResult) -> Self {
                Self {
                    count: Ok(value.count),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminEventsGetLatestSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnAdminEventsGetLatestResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminEventsGetLatestSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminEventsGetLatestSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminEventsGetLatestResult>,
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

        impl ::std::convert::TryFrom<MconnAdminEventsGetLatestSuccess>
            for super::MconnAdminEventsGetLatestSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminEventsGetLatestSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminEventsGetLatestSuccess>
            for MconnAdminEventsGetLatestSuccess
        {
            fn from(value: super::MconnAdminEventsGetLatestSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminEventsGetResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            cursor: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::vec::Vec<super::MconnEventMetadata>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminEventsGetResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    cursor: Ok(Default::default()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnAdminEventsGetResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn cursor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cursor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cursor: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnEventMetadata>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminEventsGetResult> for super::MconnAdminEventsGetResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminEventsGetResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    cursor: value.cursor?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminEventsGetResult> for MconnAdminEventsGetResult {
            fn from(value: super::MconnAdminEventsGetResult) -> Self {
                Self {
                    count: Ok(value.count),
                    cursor: Ok(value.cursor),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminEventsGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminEventsGetResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminEventsGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminEventsGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminEventsGetResult>,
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

        impl ::std::convert::TryFrom<MconnAdminEventsGetSuccess> for super::MconnAdminEventsGetSuccess {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminEventsGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminEventsGetSuccess> for MconnAdminEventsGetSuccess {
            fn from(value: super::MconnAdminEventsGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminFlare {
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            triggered_at: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminFlare {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    triggered_at: Err("no value supplied for triggered_at".to_string()),
                }
            }
        }

        impl MconnAdminFlare {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn triggered_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.triggered_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for triggered_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminFlare> for super::MconnAdminFlare {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminFlare,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    triggered_at: value.triggered_at?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminFlare> for MconnAdminFlare {
            fn from(value: super::MconnAdminFlare) -> Self {
                Self {
                    id: Ok(value.id),
                    triggered_at: Ok(value.triggered_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminFlareReplaceResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminFlare, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminFlareReplaceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminFlareReplaceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminFlare>,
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

        impl ::std::convert::TryFrom<MconnAdminFlareReplaceResponse>
            for super::MconnAdminFlareReplaceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminFlareReplaceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminFlareReplaceResponse>
            for MconnAdminFlareReplaceResponse
        {
            fn from(value: super::MconnAdminFlareReplaceResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosDiagnoseConnectorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnAdminMacrosDiagnoseConnectorResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminMacrosDiagnoseConnectorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminMacrosDiagnoseConnectorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminMacrosDiagnoseConnectorResult>,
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

        impl ::std::convert::TryFrom<MconnAdminMacrosDiagnoseConnectorResponse>
            for super::MconnAdminMacrosDiagnoseConnectorResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosDiagnoseConnectorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosDiagnoseConnectorResponse>
            for MconnAdminMacrosDiagnoseConnectorResponse
        {
            fn from(value: super::MconnAdminMacrosDiagnoseConnectorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosDiagnoseConnectorResult {
            connector: ::std::result::Result<
                ::std::option::Option<super::MconnAdminConnector>,
                ::std::string::String,
            >,
            device: ::std::result::Result<
                ::std::option::Option<super::MconnAdminDevice>,
                ::std::string::String,
            >,
            site: ::std::result::Result<
                ::std::option::Option<super::MconnAdminSite>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminMacrosDiagnoseConnectorResult {
            fn default() -> Self {
                Self {
                    connector: Ok(Default::default()),
                    device: Ok(Default::default()),
                    site: Ok(Default::default()),
                }
            }
        }

        impl MconnAdminMacrosDiagnoseConnectorResult {
            pub fn connector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnAdminConnector>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector: {e}"));
                self
            }
            pub fn device<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnAdminDevice>>,
                T::Error: ::std::fmt::Display,
            {
                self.device = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device: {e}"));
                self
            }
            pub fn site<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnAdminSite>>,
                T::Error: ::std::fmt::Display,
            {
                self.site = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for site: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminMacrosDiagnoseConnectorResult>
            for super::MconnAdminMacrosDiagnoseConnectorResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosDiagnoseConnectorResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector: value.connector?,
                    device: value.device?,
                    site: value.site?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosDiagnoseConnectorResult>
            for MconnAdminMacrosDiagnoseConnectorResult
        {
            fn from(value: super::MconnAdminMacrosDiagnoseConnectorResult) -> Self {
                Self {
                    connector: Ok(value.connector),
                    device: Ok(value.device),
                    site: Ok(value.site),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosProvisionLicensedConnectorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnAdminMacrosProvisionLicensedConnectorResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminMacrosProvisionLicensedConnectorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminMacrosProvisionLicensedConnectorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminMacrosProvisionLicensedConnectorResult>,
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

        impl ::std::convert::TryFrom<MconnAdminMacrosProvisionLicensedConnectorResponse>
            for super::MconnAdminMacrosProvisionLicensedConnectorResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosProvisionLicensedConnectorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosProvisionLicensedConnectorResponse>
            for MconnAdminMacrosProvisionLicensedConnectorResponse
        {
            fn from(value: super::MconnAdminMacrosProvisionLicensedConnectorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosProvisionLicensedConnectorResult {
            connector: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
            device: ::std::result::Result<super::MconnAdminDevice, ::std::string::String>,
            license_key: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminMacrosProvisionLicensedConnectorResult {
            fn default() -> Self {
                Self {
                    connector: Err("no value supplied for connector".to_string()),
                    device: Err("no value supplied for device".to_string()),
                    license_key: Err("no value supplied for license_key".to_string()),
                }
            }
        }

        impl MconnAdminMacrosProvisionLicensedConnectorResult {
            pub fn connector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
                T::Error: ::std::fmt::Display,
            {
                self.connector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector: {e}"));
                self
            }
            pub fn device<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminDevice>,
                T::Error: ::std::fmt::Display,
            {
                self.device = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device: {e}"));
                self
            }
            pub fn license_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.license_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for license_key: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminMacrosProvisionLicensedConnectorResult>
            for super::MconnAdminMacrosProvisionLicensedConnectorResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosProvisionLicensedConnectorResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector: value.connector?,
                    device: value.device?,
                    license_key: value.license_key?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosProvisionLicensedConnectorResult>
            for MconnAdminMacrosProvisionLicensedConnectorResult
        {
            fn from(value: super::MconnAdminMacrosProvisionLicensedConnectorResult) -> Self {
                Self {
                    connector: Ok(value.connector),
                    device: Ok(value.device),
                    license_key: Ok(value.license_key),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosProvisionPhysicalConnectorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnAdminMacrosProvisionPhysicalConnectorResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminMacrosProvisionPhysicalConnectorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminMacrosProvisionPhysicalConnectorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminMacrosProvisionPhysicalConnectorResult>,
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

        impl ::std::convert::TryFrom<MconnAdminMacrosProvisionPhysicalConnectorResponse>
            for super::MconnAdminMacrosProvisionPhysicalConnectorResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosProvisionPhysicalConnectorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosProvisionPhysicalConnectorResponse>
            for MconnAdminMacrosProvisionPhysicalConnectorResponse
        {
            fn from(value: super::MconnAdminMacrosProvisionPhysicalConnectorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosProvisionPhysicalConnectorResult {
            connector: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminMacrosProvisionPhysicalConnectorResult {
            fn default() -> Self {
                Self {
                    connector: Err("no value supplied for connector".to_string()),
                }
            }
        }

        impl MconnAdminMacrosProvisionPhysicalConnectorResult {
            pub fn connector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
                T::Error: ::std::fmt::Display,
            {
                self.connector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminMacrosProvisionPhysicalConnectorResult>
            for super::MconnAdminMacrosProvisionPhysicalConnectorResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosProvisionPhysicalConnectorResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector: value.connector?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosProvisionPhysicalConnectorResult>
            for MconnAdminMacrosProvisionPhysicalConnectorResult
        {
            fn from(value: super::MconnAdminMacrosProvisionPhysicalConnectorResult) -> Self {
                Self {
                    connector: Ok(value.connector),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosReportExceptionResult {
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminMacrosReportExceptionResult {
            fn default() -> Self {
                Self {
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl MconnAdminMacrosReportExceptionResult {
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

        impl ::std::convert::TryFrom<MconnAdminMacrosReportExceptionResult>
            for super::MconnAdminMacrosReportExceptionResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosReportExceptionResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosReportExceptionResult>
            for MconnAdminMacrosReportExceptionResult
        {
            fn from(value: super::MconnAdminMacrosReportExceptionResult) -> Self {
                Self {
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminMacrosReportExceptionSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnAdminMacrosReportExceptionResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminMacrosReportExceptionSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminMacrosReportExceptionSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminMacrosReportExceptionResult>,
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

        impl ::std::convert::TryFrom<MconnAdminMacrosReportExceptionSuccess>
            for super::MconnAdminMacrosReportExceptionSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminMacrosReportExceptionSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminMacrosReportExceptionSuccess>
            for MconnAdminMacrosReportExceptionSuccess
        {
            fn from(value: super::MconnAdminMacrosReportExceptionSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminSite {
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminSite {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl MconnAdminSite {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminSite> for super::MconnAdminSite {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminSite,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::MconnAdminSite> for MconnAdminSite {
            fn from(value: super::MconnAdminSite) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminSnapshotGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnSnapshot, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminSnapshotGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminSnapshotGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnSnapshot>,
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

        impl ::std::convert::TryFrom<MconnAdminSnapshotGetSuccess> for super::MconnAdminSnapshotGetSuccess {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminSnapshotGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminSnapshotGetSuccess> for MconnAdminSnapshotGetSuccess {
            fn from(value: super::MconnAdminSnapshotGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminSnapshotsGetLatestResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            items:
                ::std::result::Result<::std::vec::Vec<super::MconnSnapshot>, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminSnapshotsGetLatestResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnAdminSnapshotsGetLatestResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshot>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminSnapshotsGetLatestResult>
            for super::MconnAdminSnapshotsGetLatestResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminSnapshotsGetLatestResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminSnapshotsGetLatestResult>
            for MconnAdminSnapshotsGetLatestResult
        {
            fn from(value: super::MconnAdminSnapshotsGetLatestResult) -> Self {
                Self {
                    count: Ok(value.count),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminSnapshotsGetLatestSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnAdminSnapshotsGetLatestResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminSnapshotsGetLatestSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminSnapshotsGetLatestSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminSnapshotsGetLatestResult>,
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

        impl ::std::convert::TryFrom<MconnAdminSnapshotsGetLatestSuccess>
            for super::MconnAdminSnapshotsGetLatestSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminSnapshotsGetLatestSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminSnapshotsGetLatestSuccess>
            for MconnAdminSnapshotsGetLatestSuccess
        {
            fn from(value: super::MconnAdminSnapshotsGetLatestSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminSnapshotsGetResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            cursor: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotMetadata>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminSnapshotsGetResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    cursor: Ok(Default::default()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnAdminSnapshotsGetResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn cursor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cursor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cursor: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotMetadata>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminSnapshotsGetResult> for super::MconnAdminSnapshotsGetResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminSnapshotsGetResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    cursor: value.cursor?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminSnapshotsGetResult> for MconnAdminSnapshotsGetResult {
            fn from(value: super::MconnAdminSnapshotsGetResult) -> Self {
                Self {
                    count: Ok(value.count),
                    cursor: Ok(value.cursor),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminSnapshotsGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result:
                ::std::result::Result<super::MconnAdminSnapshotsGetResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminSnapshotsGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminSnapshotsGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminSnapshotsGetResult>,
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

        impl ::std::convert::TryFrom<MconnAdminSnapshotsGetSuccess>
            for super::MconnAdminSnapshotsGetSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminSnapshotsGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminSnapshotsGetSuccess> for MconnAdminSnapshotsGetSuccess {
            fn from(value: super::MconnAdminSnapshotsGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminUpgradeSlot {
            connector_id: ::std::result::Result<
                ::std::option::Option<super::MconnUuid>,
                ::std::string::String,
            >,
            id: ::std::result::Result<f64, ::std::string::String>,
            started_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnAdminUpgradeSlot {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    started_at: Ok(Default::default()),
                }
            }
        }

        impl MconnAdminUpgradeSlot {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn started_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.started_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for started_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnAdminUpgradeSlot> for super::MconnAdminUpgradeSlot {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminUpgradeSlot,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    id: value.id?,
                    started_at: value.started_at?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminUpgradeSlot> for MconnAdminUpgradeSlot {
            fn from(value: super::MconnAdminUpgradeSlot) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    id: Ok(value.id),
                    started_at: Ok(value.started_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminUpgradeSlotsFetchResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnAdminUpgradeSlot>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminUpgradeSlotsFetchResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminUpgradeSlotsFetchResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnAdminUpgradeSlot>>,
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

        impl ::std::convert::TryFrom<MconnAdminUpgradeSlotsFetchResponse>
            for super::MconnAdminUpgradeSlotsFetchResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminUpgradeSlotsFetchResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminUpgradeSlotsFetchResponse>
            for MconnAdminUpgradeSlotsFetchResponse
        {
            fn from(value: super::MconnAdminUpgradeSlotsFetchResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnAdminUpgradeSlotsReplaceResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnAdminUpgradeSlot>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnAdminUpgradeSlotsReplaceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnAdminUpgradeSlotsReplaceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnAdminUpgradeSlot>>,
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

        impl ::std::convert::TryFrom<MconnAdminUpgradeSlotsReplaceResponse>
            for super::MconnAdminUpgradeSlotsReplaceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnAdminUpgradeSlotsReplaceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnAdminUpgradeSlotsReplaceResponse>
            for MconnAdminUpgradeSlotsReplaceResponse
        {
            fn from(value: super::MconnAdminUpgradeSlotsReplaceResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnBadResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnNone, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnBadResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnBadResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnNone>,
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

        impl ::std::convert::TryFrom<MconnBadResponse> for super::MconnBadResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnBadResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnBadResponse> for MconnBadResponse {
            fn from(value: super::MconnBadResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCodedMessage {
            code: ::std::result::Result<f64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCodedMessage {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl MconnCodedMessage {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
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

        impl ::std::convert::TryFrom<MconnCodedMessage> for super::MconnCodedMessage {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCodedMessage,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCodedMessage> for MconnCodedMessage {
            fn from(value: super::MconnCodedMessage) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnConduitConnector {
            account_id: ::std::result::Result<super::MconnAccountId, ::std::string::String>,
        }

        impl ::std::default::Default for MconnConduitConnector {
            fn default() -> Self {
                Self {
                    account_id: Err("no value supplied for account_id".to_string()),
                }
            }
        }

        impl MconnConduitConnector {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAccountId>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnConduitConnector> for super::MconnConduitConnector {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnConduitConnector,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                })
            }
        }

        impl ::std::convert::From<super::MconnConduitConnector> for MconnConduitConnector {
            fn from(value: super::MconnConduitConnector) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnConduitFetchConnectorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnConduitFetchConnectorResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnConduitFetchConnectorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnConduitFetchConnectorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnConduitFetchConnectorResult>,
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

        impl ::std::convert::TryFrom<MconnConduitFetchConnectorResponse>
            for super::MconnConduitFetchConnectorResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnConduitFetchConnectorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnConduitFetchConnectorResponse>
            for MconnConduitFetchConnectorResponse
        {
            fn from(value: super::MconnConduitFetchConnectorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnConduitFetchConnectorResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_conduit_connector"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnConduitFetchConnectorResult(pub MconnConduitConnector);

    impl ::std::ops::Deref for MconnConduitFetchConnectorResult {
        type Target = MconnConduitConnector;
        fn deref(&self) -> &MconnConduitConnector {
            &self.0
        }
    }

    impl ::std::convert::From<MconnConduitFetchConnectorResult> for MconnConduitConnector {
        fn from(value: MconnConduitFetchConnectorResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnConduitConnector> for MconnConduitFetchConnectorResult {
        fn from(value: MconnConduitConnector) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnConnectorEventsPostResult {
            count: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for MconnConnectorEventsPostResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                }
            }
        }

        impl MconnConnectorEventsPostResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnConnectorEventsPostResult>
            for super::MconnConnectorEventsPostResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnConnectorEventsPostResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                })
            }
        }

        impl ::std::convert::From<super::MconnConnectorEventsPostResult>
            for MconnConnectorEventsPostResult
        {
            fn from(value: super::MconnConnectorEventsPostResult) -> Self {
                Self {
                    count: Ok(value.count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnConnectorEventsPostSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result:
                ::std::result::Result<super::MconnConnectorEventsPostResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnConnectorEventsPostSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnConnectorEventsPostSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnConnectorEventsPostResult>,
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

        impl ::std::convert::TryFrom<MconnConnectorEventsPostSuccess>
            for super::MconnConnectorEventsPostSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnConnectorEventsPostSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnConnectorEventsPostSuccess>
            for MconnConnectorEventsPostSuccess
        {
            fn from(value: super::MconnConnectorEventsPostSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnConnectorSnapshotsPostResult {
            count: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for MconnConnectorSnapshotsPostResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                }
            }
        }

        impl MconnConnectorSnapshotsPostResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnConnectorSnapshotsPostResult>
            for super::MconnConnectorSnapshotsPostResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnConnectorSnapshotsPostResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                })
            }
        }

        impl ::std::convert::From<super::MconnConnectorSnapshotsPostResult>
            for MconnConnectorSnapshotsPostResult
        {
            fn from(value: super::MconnConnectorSnapshotsPostResult) -> Self {
                Self {
                    count: Ok(value.count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnConnectorSnapshotsPostSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnConnectorSnapshotsPostResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnConnectorSnapshotsPostSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnConnectorSnapshotsPostSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnConnectorSnapshotsPostResult>,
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

        impl ::std::convert::TryFrom<MconnConnectorSnapshotsPostSuccess>
            for super::MconnConnectorSnapshotsPostSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnConnectorSnapshotsPostSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnConnectorSnapshotsPostSuccess>
            for MconnConnectorSnapshotsPostSuccess
        {
            fn from(value: super::MconnConnectorSnapshotsPostSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerAttestationSession {
            ak_public: ::std::result::Result<::std::string::String, ::std::string::String>,
            connector: ::std::result::Result<
                ::std::option::Option<super::MconnControllerConnectorIdentity>,
                ::std::string::String,
            >,
            device:
                ::std::result::Result<super::MconnControllerDeviceIdentity, ::std::string::String>,
            nonce: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerAttestationSession {
            fn default() -> Self {
                Self {
                    ak_public: Err("no value supplied for ak_public".to_string()),
                    connector: Ok(Default::default()),
                    device: Err("no value supplied for device".to_string()),
                    nonce: Err("no value supplied for nonce".to_string()),
                }
            }
        }

        impl MconnControllerAttestationSession {
            pub fn ak_public<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.ak_public = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ak_public: {e}"));
                self
            }
            pub fn connector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MconnControllerConnectorIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.connector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector: {e}"));
                self
            }
            pub fn device<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerDeviceIdentity>,
                T::Error: ::std::fmt::Display,
            {
                self.device = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device: {e}"));
                self
            }
            pub fn nonce<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.nonce = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for nonce: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerAttestationSession>
            for super::MconnControllerAttestationSession
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerAttestationSession,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ak_public: value.ak_public?,
                    connector: value.connector?,
                    device: value.device?,
                    nonce: value.nonce?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerAttestationSession>
            for MconnControllerAttestationSession
        {
            fn from(value: super::MconnControllerAttestationSession) -> Self {
                Self {
                    ak_public: Ok(value.ak_public),
                    connector: Ok(value.connector),
                    device: Ok(value.device),
                    nonce: Ok(value.nonce),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerBeginAttestationSessionResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerBeginAttestationSessionResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerBeginAttestationSessionResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerBeginAttestationSessionResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerBeginAttestationSessionResult>,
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

        impl ::std::convert::TryFrom<MconnControllerBeginAttestationSessionResponse>
            for super::MconnControllerBeginAttestationSessionResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerBeginAttestationSessionResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerBeginAttestationSessionResponse>
            for MconnControllerBeginAttestationSessionResponse
        {
            fn from(value: super::MconnControllerBeginAttestationSessionResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnControllerBeginAttestationSessionResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_controller_attestation_session"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerBeginAttestationSessionResult(pub MconnControllerAttestationSession);

    impl ::std::ops::Deref for MconnControllerBeginAttestationSessionResult {
        type Target = MconnControllerAttestationSession;
        fn deref(&self) -> &MconnControllerAttestationSession {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerBeginAttestationSessionResult>
        for MconnControllerAttestationSession
    {
        fn from(value: MconnControllerBeginAttestationSessionResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnControllerAttestationSession>
        for MconnControllerBeginAttestationSessionResult
    {
        fn from(value: MconnControllerAttestationSession) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerConnector {
            account_id: ::std::result::Result<super::MconnAccountId, ::std::string::String>,
            activated: ::std::result::Result<bool, ::std::string::String>,
            cloudflared_tunnel_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            cohort_desired_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            desired_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            interrupt_window_duration_hours: ::std::result::Result<f64, ::std::string::String>,
            interrupt_window_hour_of_day: ::std::result::Result<f64, ::std::string::String>,
            last_heartbeat: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_seen_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            pinned_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            timezone: ::std::result::Result<::std::string::String, ::std::string::String>,
            upgrade_asap: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerConnector {
            fn default() -> Self {
                Self {
                    account_id: Err("no value supplied for account_id".to_string()),
                    activated: Err("no value supplied for activated".to_string()),
                    cloudflared_tunnel_token: Ok(Default::default()),
                    cohort_desired_version: Ok(Default::default()),
                    desired_version: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    interrupt_window_duration_hours: Err(
                        "no value supplied for interrupt_window_duration_hours".to_string(),
                    ),
                    interrupt_window_hour_of_day: Err(
                        "no value supplied for interrupt_window_hour_of_day".to_string(),
                    ),
                    last_heartbeat: Ok(Default::default()),
                    last_seen_version: Ok(Default::default()),
                    pinned_version: Ok(Default::default()),
                    timezone: Err("no value supplied for timezone".to_string()),
                    upgrade_asap: Err("no value supplied for upgrade_asap".to_string()),
                }
            }
        }

        impl MconnControllerConnector {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAccountId>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn cloudflared_tunnel_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cloudflared_tunnel_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cloudflared_tunnel_token: {e}")
                });
                self
            }
            pub fn cohort_desired_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cohort_desired_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cohort_desired_version: {e}")
                });
                self
            }
            pub fn desired_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.desired_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for desired_version: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn interrupt_window_duration_hours<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_duration_hours = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for interrupt_window_duration_hours: {e}"
                    )
                });
                self
            }
            pub fn interrupt_window_hour_of_day<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_hour_of_day = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interrupt_window_hour_of_day: {e}")
                });
                self
            }
            pub fn last_heartbeat<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_heartbeat = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_heartbeat: {e}")
                });
                self
            }
            pub fn last_seen_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_seen_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_seen_version: {e}")
                });
                self
            }
            pub fn pinned_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pinned_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for pinned_version: {e}")
                });
                self
            }
            pub fn timezone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.timezone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timezone: {e}"));
                self
            }
            pub fn upgrade_asap<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.upgrade_asap = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for upgrade_asap: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerConnector> for super::MconnControllerConnector {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerConnector,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                    activated: value.activated?,
                    cloudflared_tunnel_token: value.cloudflared_tunnel_token?,
                    cohort_desired_version: value.cohort_desired_version?,
                    desired_version: value.desired_version?,
                    id: value.id?,
                    interrupt_window_duration_hours: value.interrupt_window_duration_hours?,
                    interrupt_window_hour_of_day: value.interrupt_window_hour_of_day?,
                    last_heartbeat: value.last_heartbeat?,
                    last_seen_version: value.last_seen_version?,
                    pinned_version: value.pinned_version?,
                    timezone: value.timezone?,
                    upgrade_asap: value.upgrade_asap?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerConnector> for MconnControllerConnector {
            fn from(value: super::MconnControllerConnector) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                    activated: Ok(value.activated),
                    cloudflared_tunnel_token: Ok(value.cloudflared_tunnel_token),
                    cohort_desired_version: Ok(value.cohort_desired_version),
                    desired_version: Ok(value.desired_version),
                    id: Ok(value.id),
                    interrupt_window_duration_hours: Ok(value.interrupt_window_duration_hours),
                    interrupt_window_hour_of_day: Ok(value.interrupt_window_hour_of_day),
                    last_heartbeat: Ok(value.last_heartbeat),
                    last_seen_version: Ok(value.last_seen_version),
                    pinned_version: Ok(value.pinned_version),
                    timezone: Ok(value.timezone),
                    upgrade_asap: Ok(value.upgrade_asap),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerConnectorIdentity {
            account_id: ::std::result::Result<super::MconnAccountId, ::std::string::String>,
            activated: ::std::result::Result<bool, ::std::string::String>,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerConnectorIdentity {
            fn default() -> Self {
                Self {
                    account_id: Err("no value supplied for account_id".to_string()),
                    activated: Err("no value supplied for activated".to_string()),
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl MconnControllerConnectorIdentity {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAccountId>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerConnectorIdentity>
            for super::MconnControllerConnectorIdentity
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerConnectorIdentity,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                    activated: value.activated?,
                    id: value.id?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerConnectorIdentity>
            for MconnControllerConnectorIdentity
        {
            fn from(value: super::MconnControllerConnectorIdentity) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                    activated: Ok(value.activated),
                    id: Ok(value.id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerDevice {
            crypt_key: ::std::result::Result<::std::string::String, ::std::string::String>,
            crypt_key_rotation_finished_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            imaged_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_crypt_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            serial_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnControllerDevice {
            fn default() -> Self {
                Self {
                    crypt_key: Err("no value supplied for crypt_key".to_string()),
                    crypt_key_rotation_finished_at: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    imaged_at: Ok(Default::default()),
                    last_crypt_key: Ok(Default::default()),
                    serial_number: Ok(Default::default()),
                }
            }
        }

        impl MconnControllerDevice {
            pub fn crypt_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for crypt_key: {e}"));
                self
            }
            pub fn crypt_key_rotation_finished_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.crypt_key_rotation_finished_at = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for crypt_key_rotation_finished_at: {e}"
                    )
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn imaged_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.imaged_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for imaged_at: {e}"));
                self
            }
            pub fn last_crypt_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_crypt_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_crypt_key: {e}")
                });
                self
            }
            pub fn serial_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.serial_number = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for serial_number: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerDevice> for super::MconnControllerDevice {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerDevice,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    crypt_key: value.crypt_key?,
                    crypt_key_rotation_finished_at: value.crypt_key_rotation_finished_at?,
                    id: value.id?,
                    imaged_at: value.imaged_at?,
                    last_crypt_key: value.last_crypt_key?,
                    serial_number: value.serial_number?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerDevice> for MconnControllerDevice {
            fn from(value: super::MconnControllerDevice) -> Self {
                Self {
                    crypt_key: Ok(value.crypt_key),
                    crypt_key_rotation_finished_at: Ok(value.crypt_key_rotation_finished_at),
                    id: Ok(value.id),
                    imaged_at: Ok(value.imaged_at),
                    last_crypt_key: Ok(value.last_crypt_key),
                    serial_number: Ok(value.serial_number),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerDeviceIdentity {
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            imaged_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            serial_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnControllerDeviceIdentity {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    imaged_at: Ok(Default::default()),
                    serial_number: Ok(Default::default()),
                }
            }
        }

        impl MconnControllerDeviceIdentity {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn imaged_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.imaged_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for imaged_at: {e}"));
                self
            }
            pub fn serial_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.serial_number = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for serial_number: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerDeviceIdentity>
            for super::MconnControllerDeviceIdentity
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerDeviceIdentity,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    imaged_at: value.imaged_at?,
                    serial_number: value.serial_number?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerDeviceIdentity> for MconnControllerDeviceIdentity {
            fn from(value: super::MconnControllerDeviceIdentity) -> Self {
                Self {
                    id: Ok(value.id),
                    imaged_at: Ok(value.imaged_at),
                    serial_number: Ok(value.serial_number),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerEndAttestationSessionResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerEndAttestationSessionResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerEndAttestationSessionResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerEndAttestationSessionResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerEndAttestationSessionResult>,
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

        impl ::std::convert::TryFrom<MconnControllerEndAttestationSessionResponse>
            for super::MconnControllerEndAttestationSessionResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerEndAttestationSessionResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerEndAttestationSessionResponse>
            for MconnControllerEndAttestationSessionResponse
        {
            fn from(value: super::MconnControllerEndAttestationSessionResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnControllerEndAttestationSessionResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_controller_attestation_session"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerEndAttestationSessionResult(pub MconnControllerAttestationSession);

    impl ::std::ops::Deref for MconnControllerEndAttestationSessionResult {
        type Target = MconnControllerAttestationSession;
        fn deref(&self) -> &MconnControllerAttestationSession {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerEndAttestationSessionResult>
        for MconnControllerAttestationSession
    {
        fn from(value: MconnControllerEndAttestationSessionResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnControllerAttestationSession>
        for MconnControllerEndAttestationSessionResult
    {
        fn from(value: MconnControllerAttestationSession) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerFetchCloudflaredTokenResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerFetchCloudflaredTokenResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerFetchCloudflaredTokenResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerFetchCloudflaredTokenResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerFetchCloudflaredTokenResult>,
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

        impl ::std::convert::TryFrom<MconnControllerFetchCloudflaredTokenResponse>
            for super::MconnControllerFetchCloudflaredTokenResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerFetchCloudflaredTokenResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerFetchCloudflaredTokenResponse>
            for MconnControllerFetchCloudflaredTokenResponse
        {
            fn from(value: super::MconnControllerFetchCloudflaredTokenResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerFetchCloudflaredTokenResult(pub ::std::string::String);

    impl ::std::ops::Deref for MconnControllerFetchCloudflaredTokenResult {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerFetchCloudflaredTokenResult> for ::std::string::String {
        fn from(value: MconnControllerFetchCloudflaredTokenResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for MconnControllerFetchCloudflaredTokenResult {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for MconnControllerFetchCloudflaredTokenResult {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for MconnControllerFetchCloudflaredTokenResult {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerFetchConnectorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerFetchConnectorResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerFetchConnectorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerFetchConnectorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerFetchConnectorResult>,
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

        impl ::std::convert::TryFrom<MconnControllerFetchConnectorResponse>
            for super::MconnControllerFetchConnectorResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerFetchConnectorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerFetchConnectorResponse>
            for MconnControllerFetchConnectorResponse
        {
            fn from(value: super::MconnControllerFetchConnectorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnControllerFetchConnectorResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_controller_connector"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerFetchConnectorResult(pub MconnControllerConnector);

    impl ::std::ops::Deref for MconnControllerFetchConnectorResult {
        type Target = MconnControllerConnector;
        fn deref(&self) -> &MconnControllerConnector {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerFetchConnectorResult> for MconnControllerConnector {
        fn from(value: MconnControllerFetchConnectorResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnControllerConnector> for MconnControllerFetchConnectorResult {
        fn from(value: MconnControllerConnector) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerFetchDeviceResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerFetchDeviceResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerFetchDeviceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerFetchDeviceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerFetchDeviceResult>,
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

        impl ::std::convert::TryFrom<MconnControllerFetchDeviceResponse>
            for super::MconnControllerFetchDeviceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerFetchDeviceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerFetchDeviceResponse>
            for MconnControllerFetchDeviceResponse
        {
            fn from(value: super::MconnControllerFetchDeviceResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnControllerFetchDeviceResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_controller_device"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerFetchDeviceResult(pub MconnControllerDevice);

    impl ::std::ops::Deref for MconnControllerFetchDeviceResult {
        type Target = MconnControllerDevice;
        fn deref(&self) -> &MconnControllerDevice {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerFetchDeviceResult> for MconnControllerDevice {
        fn from(value: MconnControllerFetchDeviceResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnControllerDevice> for MconnControllerFetchDeviceResult {
        fn from(value: MconnControllerDevice) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerFetchFlareResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerFetchFlareResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerFetchFlareResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerFetchFlareResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerFetchFlareResult>,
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

        impl ::std::convert::TryFrom<MconnControllerFetchFlareResponse>
            for super::MconnControllerFetchFlareResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerFetchFlareResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerFetchFlareResponse>
            for MconnControllerFetchFlareResponse
        {
            fn from(value: super::MconnControllerFetchFlareResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnControllerFetchFlareResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/mconn_controller_flare"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerFetchFlareResult(pub MconnControllerFlare);

    impl ::std::ops::Deref for MconnControllerFetchFlareResult {
        type Target = MconnControllerFlare;
        fn deref(&self) -> &MconnControllerFlare {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerFetchFlareResult> for MconnControllerFlare {
        fn from(value: MconnControllerFetchFlareResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<MconnControllerFlare> for MconnControllerFetchFlareResult {
        fn from(value: MconnControllerFlare) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerFetchUpgradeSlotsResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnControllerUpgradeSlot>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerFetchUpgradeSlotsResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerFetchUpgradeSlotsResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnControllerUpgradeSlot>>,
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

        impl ::std::convert::TryFrom<MconnControllerFetchUpgradeSlotsResponse>
            for super::MconnControllerFetchUpgradeSlotsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerFetchUpgradeSlotsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerFetchUpgradeSlotsResponse>
            for MconnControllerFetchUpgradeSlotsResponse
        {
            fn from(value: super::MconnControllerFetchUpgradeSlotsResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerFlare {
            triggered_at: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerFlare {
            fn default() -> Self {
                Self {
                    triggered_at: Err("no value supplied for triggered_at".to_string()),
                }
            }
        }

        impl MconnControllerFlare {
            pub fn triggered_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.triggered_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for triggered_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerFlare> for super::MconnControllerFlare {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerFlare,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    triggered_at: value.triggered_at?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerFlare> for MconnControllerFlare {
            fn from(value: super::MconnControllerFlare) -> Self {
                Self {
                    triggered_at: Ok(value.triggered_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerIdentifyEkCertResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerIdentifyEkCertResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerIdentifyEkCertResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerIdentifyEkCertResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerIdentifyEkCertResult>,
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

        impl ::std::convert::TryFrom<MconnControllerIdentifyEkCertResponse>
            for super::MconnControllerIdentifyEkCertResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerIdentifyEkCertResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerIdentifyEkCertResponse>
            for MconnControllerIdentifyEkCertResponse
        {
            fn from(value: super::MconnControllerIdentifyEkCertResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerIdentifyEkCertResult {
            connector: ::std::result::Result<
                ::std::option::Option<super::MconnControllerConnectorIdentity>,
                ::std::string::String,
            >,
            device: ::std::result::Result<
                ::std::option::Option<super::MconnControllerDeviceIdentity>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnControllerIdentifyEkCertResult {
            fn default() -> Self {
                Self {
                    connector: Ok(Default::default()),
                    device: Ok(Default::default()),
                }
            }
        }

        impl MconnControllerIdentifyEkCertResult {
            pub fn connector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MconnControllerConnectorIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.connector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector: {e}"));
                self
            }
            pub fn device<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MconnControllerDeviceIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.device = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerIdentifyEkCertResult>
            for super::MconnControllerIdentifyEkCertResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerIdentifyEkCertResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector: value.connector?,
                    device: value.device?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerIdentifyEkCertResult>
            for MconnControllerIdentifyEkCertResult
        {
            fn from(value: super::MconnControllerIdentifyEkCertResult) -> Self {
                Self {
                    connector: Ok(value.connector),
                    device: Ok(value.device),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerIdentifyLicenseKeyResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerIdentifyLicenseKeyResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerIdentifyLicenseKeyResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerIdentifyLicenseKeyResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerIdentifyLicenseKeyResult>,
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

        impl ::std::convert::TryFrom<MconnControllerIdentifyLicenseKeyResponse>
            for super::MconnControllerIdentifyLicenseKeyResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerIdentifyLicenseKeyResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerIdentifyLicenseKeyResponse>
            for MconnControllerIdentifyLicenseKeyResponse
        {
            fn from(value: super::MconnControllerIdentifyLicenseKeyResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerIdentifyLicenseKeyResult {
            connector: ::std::result::Result<
                ::std::option::Option<super::MconnControllerConnectorIdentity>,
                ::std::string::String,
            >,
            device: ::std::result::Result<
                ::std::option::Option<super::MconnControllerDeviceIdentity>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnControllerIdentifyLicenseKeyResult {
            fn default() -> Self {
                Self {
                    connector: Ok(Default::default()),
                    device: Ok(Default::default()),
                }
            }
        }

        impl MconnControllerIdentifyLicenseKeyResult {
            pub fn connector<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MconnControllerConnectorIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.connector = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector: {e}"));
                self
            }
            pub fn device<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MconnControllerDeviceIdentity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.device = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerIdentifyLicenseKeyResult>
            for super::MconnControllerIdentifyLicenseKeyResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerIdentifyLicenseKeyResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector: value.connector?,
                    device: value.device?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerIdentifyLicenseKeyResult>
            for MconnControllerIdentifyLicenseKeyResult
        {
            fn from(value: super::MconnControllerIdentifyLicenseKeyResult) -> Self {
                Self {
                    connector: Ok(value.connector),
                    device: Ok(value.device),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnControllerUpdateConnectorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerUpdateConnectorResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerUpdateConnectorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerUpdateConnectorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerUpdateConnectorResult>,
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

        impl ::std::convert::TryFrom<MconnControllerUpdateConnectorResponse>
            for super::MconnControllerUpdateConnectorResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerUpdateConnectorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerUpdateConnectorResponse>
            for MconnControllerUpdateConnectorResponse
        {
            fn from(value: super::MconnControllerUpdateConnectorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnControllerUpdateConnectorResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerUpdateConnectorResult(
        pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    );

    impl ::std::ops::Deref for MconnControllerUpdateConnectorResult {
        type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
        fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerUpdateConnectorResult>
        for ::serde_json::Map<::std::string::String, ::serde_json::Value>
    {
        fn from(value: MconnControllerUpdateConnectorResult) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerUpdateDeviceResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerUpdateDeviceResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnControllerUpdateDeviceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnControllerUpdateDeviceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerUpdateDeviceResult>,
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

        impl ::std::convert::TryFrom<MconnControllerUpdateDeviceResponse>
            for super::MconnControllerUpdateDeviceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerUpdateDeviceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerUpdateDeviceResponse>
            for MconnControllerUpdateDeviceResponse
        {
            fn from(value: super::MconnControllerUpdateDeviceResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnControllerUpdateDeviceResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnControllerUpdateDeviceResult(
        pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    );

    impl ::std::ops::Deref for MconnControllerUpdateDeviceResult {
        type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
        fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
            &self.0
        }
    }

    impl ::std::convert::From<MconnControllerUpdateDeviceResult>
        for ::serde_json::Map<::std::string::String, ::serde_json::Value>
    {
        fn from(value: MconnControllerUpdateDeviceResult) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnControllerUpgradeSlot {
            connector_id: ::std::result::Result<
                ::std::option::Option<super::MconnUuid>,
                ::std::string::String,
            >,
            id: ::std::result::Result<f64, ::std::string::String>,
            started_at: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnControllerUpgradeSlot {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    started_at: Ok(Default::default()),
                }
            }
        }

        impl MconnControllerUpgradeSlot {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnUuid>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn started_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.started_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for started_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnControllerUpgradeSlot> for super::MconnControllerUpgradeSlot {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnControllerUpgradeSlot,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    id: value.id?,
                    started_at: value.started_at?,
                })
            }
        }

        impl ::std::convert::From<super::MconnControllerUpgradeSlot> for MconnControllerUpgradeSlot {
            fn from(value: super::MconnControllerUpgradeSlot) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    id: Ok(value.id),
                    started_at: Ok(value.started_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCreateAttestationSessionResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerAttestationSession,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCreateAttestationSessionResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCreateAttestationSessionResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerAttestationSession>,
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

        impl ::std::convert::TryFrom<MconnCreateAttestationSessionResponse>
            for super::MconnCreateAttestationSessionResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCreateAttestationSessionResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCreateAttestationSessionResponse>
            for MconnCreateAttestationSessionResponse
        {
            fn from(value: super::MconnCreateAttestationSessionResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCreateConnectorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnAdminConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCreateConnectorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCreateConnectorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnAdminConnector>,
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

        impl ::std::convert::TryFrom<MconnCreateConnectorResponse> for super::MconnCreateConnectorResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCreateConnectorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCreateConnectorResponse> for MconnCreateConnectorResponse {
            fn from(value: super::MconnCreateConnectorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnector {
            activated: ::std::result::Result<bool, ::std::string::String>,
            device: ::std::result::Result<
                ::std::option::Option<super::MconnCustomerDevice>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            interrupt_window_duration_hours: ::std::result::Result<f64, ::std::string::String>,
            interrupt_window_hour_of_day: ::std::result::Result<f64, ::std::string::String>,
            last_heartbeat: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_seen_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_updated: ::std::result::Result<::std::string::String, ::std::string::String>,
            license_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            notes: ::std::result::Result<::std::string::String, ::std::string::String>,
            timezone: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerConnector {
            fn default() -> Self {
                Self {
                    activated: Err("no value supplied for activated".to_string()),
                    device: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    interrupt_window_duration_hours: Err(
                        "no value supplied for interrupt_window_duration_hours".to_string(),
                    ),
                    interrupt_window_hour_of_day: Err(
                        "no value supplied for interrupt_window_hour_of_day".to_string(),
                    ),
                    last_heartbeat: Ok(Default::default()),
                    last_seen_version: Ok(Default::default()),
                    last_updated: Err("no value supplied for last_updated".to_string()),
                    license_key: Ok(Default::default()),
                    notes: Err("no value supplied for notes".to_string()),
                    timezone: Err("no value supplied for timezone".to_string()),
                }
            }
        }

        impl MconnCustomerConnector {
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn device<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MconnCustomerDevice>>,
                T::Error: ::std::fmt::Display,
            {
                self.device = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn interrupt_window_duration_hours<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_duration_hours = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for interrupt_window_duration_hours: {e}"
                    )
                });
                self
            }
            pub fn interrupt_window_hour_of_day<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_hour_of_day = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interrupt_window_hour_of_day: {e}")
                });
                self
            }
            pub fn last_heartbeat<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_heartbeat = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_heartbeat: {e}")
                });
                self
            }
            pub fn last_seen_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_seen_version = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_seen_version: {e}")
                });
                self
            }
            pub fn last_updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.last_updated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_updated: {e}"));
                self
            }
            pub fn license_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.license_key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for license_key: {e}"));
                self
            }
            pub fn notes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.notes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for notes: {e}"));
                self
            }
            pub fn timezone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.timezone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timezone: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerConnector> for super::MconnCustomerConnector {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnector,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    activated: value.activated?,
                    device: value.device?,
                    id: value.id?,
                    interrupt_window_duration_hours: value.interrupt_window_duration_hours?,
                    interrupt_window_hour_of_day: value.interrupt_window_hour_of_day?,
                    last_heartbeat: value.last_heartbeat?,
                    last_seen_version: value.last_seen_version?,
                    last_updated: value.last_updated?,
                    license_key: value.license_key?,
                    notes: value.notes?,
                    timezone: value.timezone?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnector> for MconnCustomerConnector {
            fn from(value: super::MconnCustomerConnector) -> Self {
                Self {
                    activated: Ok(value.activated),
                    device: Ok(value.device),
                    id: Ok(value.id),
                    interrupt_window_duration_hours: Ok(value.interrupt_window_duration_hours),
                    interrupt_window_hour_of_day: Ok(value.interrupt_window_hour_of_day),
                    last_heartbeat: Ok(value.last_heartbeat),
                    last_seen_version: Ok(value.last_seen_version),
                    last_updated: Ok(value.last_updated),
                    license_key: Ok(value.license_key),
                    notes: Ok(value.notes),
                    timezone: Ok(value.timezone),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorCreateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnCustomerConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerConnectorCreateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerConnectorCreateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerConnector>,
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

        impl ::std::convert::TryFrom<MconnCustomerConnectorCreateResponse>
            for super::MconnCustomerConnectorCreateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorCreateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorCreateResponse>
            for MconnCustomerConnectorCreateResponse
        {
            fn from(value: super::MconnCustomerConnectorCreateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorDeleteResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnCustomerConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerConnectorDeleteResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerConnectorDeleteResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerConnector>,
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

        impl ::std::convert::TryFrom<MconnCustomerConnectorDeleteResponse>
            for super::MconnCustomerConnectorDeleteResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorDeleteResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorDeleteResponse>
            for MconnCustomerConnectorDeleteResponse
        {
            fn from(value: super::MconnCustomerConnectorDeleteResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorFetchResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnCustomerConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerConnectorFetchResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerConnectorFetchResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerConnector>,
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

        impl ::std::convert::TryFrom<MconnCustomerConnectorFetchResponse>
            for super::MconnCustomerConnectorFetchResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorFetchResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorFetchResponse>
            for MconnCustomerConnectorFetchResponse
        {
            fn from(value: super::MconnCustomerConnectorFetchResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorFields {
            activated: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            interrupt_window_duration_hours:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            interrupt_window_hour_of_day:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            notes: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            timezone: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerConnectorFields {
            fn default() -> Self {
                Self {
                    activated: Ok(Default::default()),
                    interrupt_window_duration_hours: Ok(Default::default()),
                    interrupt_window_hour_of_day: Ok(Default::default()),
                    notes: Ok(Default::default()),
                    timezone: Ok(Default::default()),
                }
            }
        }

        impl MconnCustomerConnectorFields {
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn interrupt_window_duration_hours<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_duration_hours = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for interrupt_window_duration_hours: {e}"
                    )
                });
                self
            }
            pub fn interrupt_window_hour_of_day<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_hour_of_day = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interrupt_window_hour_of_day: {e}")
                });
                self
            }
            pub fn notes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.notes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for notes: {e}"));
                self
            }
            pub fn timezone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.timezone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timezone: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerConnectorFields> for super::MconnCustomerConnectorFields {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorFields,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    activated: value.activated?,
                    interrupt_window_duration_hours: value.interrupt_window_duration_hours?,
                    interrupt_window_hour_of_day: value.interrupt_window_hour_of_day?,
                    notes: value.notes?,
                    timezone: value.timezone?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorFields> for MconnCustomerConnectorFields {
            fn from(value: super::MconnCustomerConnectorFields) -> Self {
                Self {
                    activated: Ok(value.activated),
                    interrupt_window_duration_hours: Ok(value.interrupt_window_duration_hours),
                    interrupt_window_hour_of_day: Ok(value.interrupt_window_hour_of_day),
                    notes: Ok(value.notes),
                    timezone: Ok(value.timezone),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorListResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::vec::Vec<super::MconnCustomerConnector>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerConnectorListResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerConnectorListResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCustomerConnector>>,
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

        impl ::std::convert::TryFrom<MconnCustomerConnectorListResponse>
            for super::MconnCustomerConnectorListResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorListResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorListResponse>
            for MconnCustomerConnectorListResponse
        {
            fn from(value: super::MconnCustomerConnectorListResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorUpdateRequest {
            activated: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            interrupt_window_duration_hours:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            interrupt_window_hour_of_day:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            notes: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provision_license:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            timezone: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerConnectorUpdateRequest {
            fn default() -> Self {
                Self {
                    activated: Ok(Default::default()),
                    interrupt_window_duration_hours: Ok(Default::default()),
                    interrupt_window_hour_of_day: Ok(Default::default()),
                    notes: Ok(Default::default()),
                    provision_license: Ok(Default::default()),
                    timezone: Ok(Default::default()),
                }
            }
        }

        impl MconnCustomerConnectorUpdateRequest {
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn interrupt_window_duration_hours<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_duration_hours = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for interrupt_window_duration_hours: {e}"
                    )
                });
                self
            }
            pub fn interrupt_window_hour_of_day<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_hour_of_day = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interrupt_window_hour_of_day: {e}")
                });
                self
            }
            pub fn notes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.notes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for notes: {e}"));
                self
            }
            pub fn provision_license<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.provision_license = value.try_into().map_err(|e| {
                    format!("error converting supplied value for provision_license: {e}")
                });
                self
            }
            pub fn timezone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.timezone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timezone: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerConnectorUpdateRequest>
            for super::MconnCustomerConnectorUpdateRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorUpdateRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    activated: value.activated?,
                    interrupt_window_duration_hours: value.interrupt_window_duration_hours?,
                    interrupt_window_hour_of_day: value.interrupt_window_hour_of_day?,
                    notes: value.notes?,
                    provision_license: value.provision_license?,
                    timezone: value.timezone?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorUpdateRequest>
            for MconnCustomerConnectorUpdateRequest
        {
            fn from(value: super::MconnCustomerConnectorUpdateRequest) -> Self {
                Self {
                    activated: Ok(value.activated),
                    interrupt_window_duration_hours: Ok(value.interrupt_window_duration_hours),
                    interrupt_window_hour_of_day: Ok(value.interrupt_window_hour_of_day),
                    notes: Ok(value.notes),
                    provision_license: Ok(value.provision_license),
                    timezone: Ok(value.timezone),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorUpdateResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnCustomerConnector, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerConnectorUpdateResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerConnectorUpdateResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerConnector>,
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

        impl ::std::convert::TryFrom<MconnCustomerConnectorUpdateResponse>
            for super::MconnCustomerConnectorUpdateResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorUpdateResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorUpdateResponse>
            for MconnCustomerConnectorUpdateResponse
        {
            fn from(value: super::MconnCustomerConnectorUpdateResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerDevice {
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
            serial_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerDevice {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    serial_number: Ok(Default::default()),
                }
            }
        }

        impl MconnCustomerDevice {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn serial_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.serial_number = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for serial_number: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerDevice> for super::MconnCustomerDevice {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerDevice,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    serial_number: value.serial_number?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerDevice> for MconnCustomerDevice {
            fn from(value: super::MconnCustomerDevice) -> Self {
                Self {
                    id: Ok(value.id),
                    serial_number: Ok(value.serial_number),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerDeviceOptions {
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            provision_license:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            serial_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerDeviceOptions {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    provision_license: Ok(Default::default()),
                    serial_number: Ok(Default::default()),
                }
            }
        }

        impl MconnCustomerDeviceOptions {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn provision_license<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.provision_license = value.try_into().map_err(|e| {
                    format!("error converting supplied value for provision_license: {e}")
                });
                self
            }
            pub fn serial_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.serial_number = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for serial_number: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerDeviceOptions> for super::MconnCustomerDeviceOptions {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerDeviceOptions,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    provision_license: value.provision_license?,
                    serial_number: value.serial_number?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerDeviceOptions> for MconnCustomerDeviceOptions {
            fn from(value: super::MconnCustomerDeviceOptions) -> Self {
                Self {
                    id: Ok(value.id),
                    provision_license: Ok(value.provision_license),
                    serial_number: Ok(value.serial_number),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerEventGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnRecordedEvent, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerEventGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerEventGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnRecordedEvent>,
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

        impl ::std::convert::TryFrom<MconnCustomerEventGetSuccess> for super::MconnCustomerEventGetSuccess {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerEventGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerEventGetSuccess> for MconnCustomerEventGetSuccess {
            fn from(value: super::MconnCustomerEventGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerEventsGetLatestResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            items: ::std::result::Result<
                ::std::vec::Vec<super::MconnRecordedEvent>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerEventsGetLatestResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnCustomerEventsGetLatestResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnRecordedEvent>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerEventsGetLatestResult>
            for super::MconnCustomerEventsGetLatestResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerEventsGetLatestResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerEventsGetLatestResult>
            for MconnCustomerEventsGetLatestResult
        {
            fn from(value: super::MconnCustomerEventsGetLatestResult) -> Self {
                Self {
                    count: Ok(value.count),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerEventsGetLatestSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnCustomerEventsGetLatestResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerEventsGetLatestSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerEventsGetLatestSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerEventsGetLatestResult>,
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

        impl ::std::convert::TryFrom<MconnCustomerEventsGetLatestSuccess>
            for super::MconnCustomerEventsGetLatestSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerEventsGetLatestSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerEventsGetLatestSuccess>
            for MconnCustomerEventsGetLatestSuccess
        {
            fn from(value: super::MconnCustomerEventsGetLatestSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerEventsGetResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            cursor: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::vec::Vec<super::MconnEventMetadata>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerEventsGetResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    cursor: Ok(Default::default()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnCustomerEventsGetResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn cursor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cursor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cursor: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnEventMetadata>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerEventsGetResult> for super::MconnCustomerEventsGetResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerEventsGetResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    cursor: value.cursor?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerEventsGetResult> for MconnCustomerEventsGetResult {
            fn from(value: super::MconnCustomerEventsGetResult) -> Self {
                Self {
                    count: Ok(value.count),
                    cursor: Ok(value.cursor),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerEventsGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result:
                ::std::result::Result<super::MconnCustomerEventsGetResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerEventsGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerEventsGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerEventsGetResult>,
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

        impl ::std::convert::TryFrom<MconnCustomerEventsGetSuccess>
            for super::MconnCustomerEventsGetSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerEventsGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerEventsGetSuccess> for MconnCustomerEventsGetSuccess {
            fn from(value: super::MconnCustomerEventsGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerSnapshotGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnSnapshot, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerSnapshotGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerSnapshotGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnSnapshot>,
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

        impl ::std::convert::TryFrom<MconnCustomerSnapshotGetSuccess>
            for super::MconnCustomerSnapshotGetSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerSnapshotGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerSnapshotGetSuccess>
            for MconnCustomerSnapshotGetSuccess
        {
            fn from(value: super::MconnCustomerSnapshotGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerSnapshotsGetLatestResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            items:
                ::std::result::Result<::std::vec::Vec<super::MconnSnapshot>, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerSnapshotsGetLatestResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnCustomerSnapshotsGetLatestResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshot>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerSnapshotsGetLatestResult>
            for super::MconnCustomerSnapshotsGetLatestResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerSnapshotsGetLatestResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerSnapshotsGetLatestResult>
            for MconnCustomerSnapshotsGetLatestResult
        {
            fn from(value: super::MconnCustomerSnapshotsGetLatestResult) -> Self {
                Self {
                    count: Ok(value.count),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerSnapshotsGetLatestSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnCustomerSnapshotsGetLatestResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerSnapshotsGetLatestSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerSnapshotsGetLatestSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerSnapshotsGetLatestResult>,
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

        impl ::std::convert::TryFrom<MconnCustomerSnapshotsGetLatestSuccess>
            for super::MconnCustomerSnapshotsGetLatestSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerSnapshotsGetLatestSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerSnapshotsGetLatestSuccess>
            for MconnCustomerSnapshotsGetLatestSuccess
        {
            fn from(value: super::MconnCustomerSnapshotsGetLatestSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerSnapshotsGetResult {
            count: ::std::result::Result<f64, ::std::string::String>,
            cursor: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            items: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotMetadata>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerSnapshotsGetResult {
            fn default() -> Self {
                Self {
                    count: Err("no value supplied for count".to_string()),
                    cursor: Ok(Default::default()),
                    items: Err("no value supplied for items".to_string()),
                }
            }
        }

        impl MconnCustomerSnapshotsGetResult {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn cursor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cursor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cursor: {e}"));
                self
            }
            pub fn items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotMetadata>>,
                T::Error: ::std::fmt::Display,
            {
                self.items = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for items: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerSnapshotsGetResult>
            for super::MconnCustomerSnapshotsGetResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerSnapshotsGetResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    cursor: value.cursor?,
                    items: value.items?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerSnapshotsGetResult>
            for MconnCustomerSnapshotsGetResult
        {
            fn from(value: super::MconnCustomerSnapshotsGetResult) -> Self {
                Self {
                    count: Ok(value.count),
                    cursor: Ok(value.cursor),
                    items: Ok(value.items),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerSnapshotsGetSuccess {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnCustomerSnapshotsGetResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnCustomerSnapshotsGetSuccess {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnCustomerSnapshotsGetSuccess {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerSnapshotsGetResult>,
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

        impl ::std::convert::TryFrom<MconnCustomerSnapshotsGetSuccess>
            for super::MconnCustomerSnapshotsGetSuccess
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerSnapshotsGetSuccess,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerSnapshotsGetSuccess>
            for MconnCustomerSnapshotsGetSuccess
        {
            fn from(value: super::MconnCustomerSnapshotsGetSuccess) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnDeleteAttestationSessionResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                super::MconnControllerAttestationSession,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnDeleteAttestationSessionResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnDeleteAttestationSessionResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerAttestationSession>,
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

        impl ::std::convert::TryFrom<MconnDeleteAttestationSessionResponse>
            for super::MconnDeleteAttestationSessionResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnDeleteAttestationSessionResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnDeleteAttestationSessionResponse>
            for MconnDeleteAttestationSessionResponse
        {
            fn from(value: super::MconnDeleteAttestationSessionResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnDeleteControllerFlareResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnControllerFlare, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnDeleteControllerFlareResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnDeleteControllerFlareResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnControllerFlare>,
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

        impl ::std::convert::TryFrom<MconnDeleteControllerFlareResponse>
            for super::MconnDeleteControllerFlareResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnDeleteControllerFlareResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnDeleteControllerFlareResponse>
            for MconnDeleteControllerFlareResponse
        {
            fn from(value: super::MconnDeleteControllerFlareResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnEnvelope {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnEnvelope {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnEnvelope {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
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

        impl ::std::convert::TryFrom<MconnEnvelope> for super::MconnEnvelope {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnEnvelope,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnEnvelope> for MconnEnvelope {
            fn from(value: super::MconnEnvelope) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnEvent`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Initialized process",
    ///          "type": "string",
    ///          "enum": [
    ///            "Init"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Stopped process",
    ///          "type": "string",
    ///          "enum": [
    ///            "Leave"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Started attestation",
    ///          "type": "string",
    ///          "enum": [
    ///            "StartAttestation"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Finished attestation",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishAttestationSuccess"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Failed attestation",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishAttestationFailure"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Started crypt key rotation",
    ///          "type": "string",
    ///          "enum": [
    ///            "StartRotateCryptKey"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Finished crypt key rotation",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishRotateCryptKeySuccess"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Failed crypt key rotation",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishRotateCryptKeyFailure"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Started PKI rotation",
    ///          "type": "string",
    ///          "enum": [
    ///            "StartRotatePki"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Finished PKI rotation",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishRotatePkiSuccess"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Failed PKI rotation",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishRotatePkiFailure"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k",
    ///        "url"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Started upgrade",
    ///          "type": "string",
    ///          "enum": [
    ///            "StartUpgrade"
    ///          ]
    ///        },
    ///        "url": {
    ///          "description": "Location of upgrade bundle",
    ///          "type": "string"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Finished upgrade",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishUpgradeSuccess"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Failed upgrade",
    ///          "type": "string",
    ///          "enum": [
    ///            "FinishUpgradeFailure"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Reconciled",
    ///          "type": "string",
    ///          "enum": [
    ///            "Reconcile"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "k"
    ///      ],
    ///      "properties": {
    ///        "k": {
    ///          "description": "Configured Cloudflared tunnel",
    ///          "type": "string",
    ///          "enum": [
    ///            "ConfigureCloudflaredTunnel"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "k", content = "url")]
    pub enum MconnEvent {
        Init,
        Leave,
        StartAttestation,
        FinishAttestationSuccess,
        FinishAttestationFailure,
        StartRotateCryptKey,
        FinishRotateCryptKeySuccess,
        FinishRotateCryptKeyFailure,
        StartRotatePki,
        FinishRotatePkiSuccess,
        FinishRotatePkiFailure,
        StartUpgrade(::std::string::String),
        FinishUpgradeSuccess,
        FinishUpgradeFailure,
        Reconcile,
        ConfigureCloudflaredTunnel,
    }

        #[derive(Clone, Debug)]
        pub struct MconnEventMetadata {
            a: ::std::result::Result<f64, ::std::string::String>,
            k: ::std::result::Result<::std::string::String, ::std::string::String>,
            n: ::std::result::Result<f64, ::std::string::String>,
            t: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for MconnEventMetadata {
            fn default() -> Self {
                Self {
                    a: Err("no value supplied for a".to_string()),
                    k: Err("no value supplied for k".to_string()),
                    n: Err("no value supplied for n".to_string()),
                    t: Err("no value supplied for t".to_string()),
                }
            }
        }

        impl MconnEventMetadata {
            pub fn a<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.a = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for a: {e}"));
                self
            }
            pub fn k<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.k = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for k: {e}"));
                self
            }
            pub fn n<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.n = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for n: {e}"));
                self
            }
            pub fn t<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.t = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for t: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnEventMetadata> for super::MconnEventMetadata {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnEventMetadata,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    a: value.a?,
                    k: value.k?,
                    n: value.n?,
                    t: value.t?,
                })
            }
        }

        impl ::std::convert::From<super::MconnEventMetadata> for MconnEventMetadata {
            fn from(value: super::MconnEventMetadata) -> Self {
                Self {
                    a: Ok(value.a),
                    k: Ok(value.k),
                    n: Ok(value.n),
                    t: Ok(value.t),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnGoodResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnGoodResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnGoodResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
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

        impl ::std::convert::TryFrom<MconnGoodResponse> for super::MconnGoodResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnGoodResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnGoodResponse> for MconnGoodResponse {
            fn from(value: super::MconnGoodResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`MconnNone`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnNone(
        pub ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
    );

    impl ::std::ops::Deref for MconnNone {
        type Target =
            ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>;
        fn deref(
            &self,
        ) -> &::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>
        {
            &self.0
        }
    }

    impl ::std::convert::From<MconnNone>
        for ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    {
        fn from(value: MconnNone) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnPartnerDevice {
            id: ::std::result::Result<super::MconnUuid, ::std::string::String>,
        }

        impl ::std::default::Default for MconnPartnerDevice {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl MconnPartnerDevice {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnUuid>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnPartnerDevice> for super::MconnPartnerDevice {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnPartnerDevice,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::MconnPartnerDevice> for MconnPartnerDevice {
            fn from(value: super::MconnPartnerDevice) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnPartnerDeviceRegisterResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::MconnPartnerDevice, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnPartnerDeviceRegisterResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnPartnerDeviceRegisterResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnPartnerDevice>,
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

        impl ::std::convert::TryFrom<MconnPartnerDeviceRegisterResponse>
            for super::MconnPartnerDeviceRegisterResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnPartnerDeviceRegisterResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnPartnerDeviceRegisterResponse>
            for MconnPartnerDeviceRegisterResponse
        {
            fn from(value: super::MconnPartnerDeviceRegisterResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnReadControllerConnectorTokenResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<::std::string::String, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnReadControllerConnectorTokenResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnReadControllerConnectorTokenResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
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

        impl ::std::convert::TryFrom<MconnReadControllerConnectorTokenResponse>
            for super::MconnReadControllerConnectorTokenResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnReadControllerConnectorTokenResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnReadControllerConnectorTokenResponse>
            for MconnReadControllerConnectorTokenResponse
        {
            fn from(value: super::MconnReadControllerConnectorTokenResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnRecordedEvent {
            e: ::std::result::Result<super::MconnEvent, ::std::string::String>,
            n: ::std::result::Result<f64, ::std::string::String>,
            t: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for MconnRecordedEvent {
            fn default() -> Self {
                Self {
                    e: Err("no value supplied for e".to_string()),
                    n: Err("no value supplied for n".to_string()),
                    t: Err("no value supplied for t".to_string()),
                }
            }
        }

        impl MconnRecordedEvent {
            pub fn e<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnEvent>,
                T::Error: ::std::fmt::Display,
            {
                self.e = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for e: {e}"));
                self
            }
            pub fn n<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.n = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for n: {e}"));
                self
            }
            pub fn t<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.t = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for t: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnRecordedEvent> for super::MconnRecordedEvent {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnRecordedEvent,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    e: value.e?,
                    n: value.n?,
                    t: value.t?,
                })
            }
        }

        impl ::std::convert::From<super::MconnRecordedEvent> for MconnRecordedEvent {
            fn from(value: super::MconnRecordedEvent) -> Self {
                Self {
                    e: Ok(value.e),
                    n: Ok(value.n),
                    t: Ok(value.t),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::MconnCodedMessage>,
                ::std::string::String,
            >,
            result: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for MconnResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl MconnResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnCodedMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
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

        impl ::std::convert::TryFrom<MconnResponse> for super::MconnResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::MconnResponse> for MconnResponse {
            fn from(value: super::MconnResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshot {
            bonds: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotBond>,
                ::std::string::String,
            >,
            count_reclaim_failures: ::std::result::Result<f64, ::std::string::String>,
            count_reclaimed_paths: ::std::result::Result<f64, ::std::string::String>,
            count_record_failed: ::std::result::Result<f64, ::std::string::String>,
            count_transmit_failures: ::std::result::Result<f64, ::std::string::String>,
            cpu_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_pressure_10s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_pressure_300s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_pressure_60s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_pressure_total_us:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_guest_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_guest_nice_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_idle_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_iowait_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_irq_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_nice_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_softirq_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_steal_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_system_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            cpu_time_user_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            dhcp_leases: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotDhcpLease>,
                ::std::string::String,
            >,
            disks: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotDisk>,
                ::std::string::String,
            >,
            ha_state: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ha_value: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            interfaces: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotInterface>,
                ::std::string::String,
            >,
            io_pressure_full_10s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            io_pressure_full_300s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            io_pressure_full_60s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            io_pressure_full_total_us:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            io_pressure_some_10s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            io_pressure_some_300s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            io_pressure_some_60s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            io_pressure_some_total_us:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            kernel_btime: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            kernel_ctxt: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            kernel_processes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            kernel_processes_blocked:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            kernel_processes_running:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            load_average_15m:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            load_average_1m:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            load_average_5m:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            load_average_cur:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            load_average_max:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_active_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_anon_hugepages_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_anon_pages_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_available_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_bounce_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_buffers_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_cached_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_cma_free_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_cma_total_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_commit_limit_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_committed_as_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_dirty_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_free_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_high_free_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_high_total_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_hugepages_free:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_hugepages_rsvd:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_hugepages_surp:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_hugepages_total:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_hugepagesize_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_inactive_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_k_reclaimable_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_kernel_stack_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_low_free_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_low_total_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_mapped_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_page_tables_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_per_cpu_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_full_10s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_full_300s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_full_60s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_full_total_us:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_some_10s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_some_300s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_some_60s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_pressure_some_total_us:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_s_reclaimable_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_s_unreclaim_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_secondary_page_tables_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_shmem_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_shmem_hugepages_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_shmem_pmd_mapped_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_slab_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_swap_cached_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_swap_free_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_swap_total_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_total_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_vmalloc_chunk_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_vmalloc_total_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_vmalloc_used_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_writeback_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_writeback_tmp_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_z_swap_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            memory_z_swapped_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            mounts: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotMount>,
                ::std::string::String,
            >,
            netdevs: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotNetdev>,
                ::std::string::String,
            >,
            snmp_icmp_in_addr_mask_reps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_addr_masks:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_csum_errors:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_dest_unreachs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_echo_reps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_echos:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_errors:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_msgs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_parm_probs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_redirects:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_src_quenchs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_time_excds:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_timestamp_reps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_in_timestamps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_addr_mask_reps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_addr_masks:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_dest_unreachs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_echo_reps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_echos:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_errors:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_msgs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_parm_probs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_redirects:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_src_quenchs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_time_excds:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_timestamp_reps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_icmp_out_timestamps:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_default_ttl:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_forw_datagrams:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_forwarding_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            snmp_ip_frag_creates:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_frag_fails:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_frag_oks:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_in_addr_errors:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_in_delivers:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_in_discards:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_in_hdr_errors:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_in_receives:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_in_unknown_protos:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_out_discards:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_out_no_routes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_out_requests:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_reasm_fails:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_reasm_oks:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_reasm_reqds:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_ip_reasm_timeout:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_active_opens:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_attempt_fails:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_curr_estab:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_estab_resets:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_in_csum_errors:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_in_errs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_in_segs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_max_conn:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_out_rsts:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_out_segs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_passive_opens:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_retrans_segs:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_rto_max:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_tcp_rto_min:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_udp_in_datagrams:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_udp_in_errors:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_udp_no_ports:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            snmp_udp_out_datagrams:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            system_boot_time_s:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            t: ::std::result::Result<f64, ::std::string::String>,
            thermals: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotThermal>,
                ::std::string::String,
            >,
            tunnels: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotTunnel>,
                ::std::string::String,
            >,
            uptime_idle_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            uptime_total_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            v: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshot {
            fn default() -> Self {
                Self {
                    bonds: Ok(Default::default()),
                    count_reclaim_failures: Err(
                        "no value supplied for count_reclaim_failures".to_string()
                    ),
                    count_reclaimed_paths: Err(
                        "no value supplied for count_reclaimed_paths".to_string()
                    ),
                    count_record_failed: Err(
                        "no value supplied for count_record_failed".to_string()
                    ),
                    count_transmit_failures: Err(
                        "no value supplied for count_transmit_failures".to_string()
                    ),
                    cpu_count: Ok(Default::default()),
                    cpu_pressure_10s: Ok(Default::default()),
                    cpu_pressure_300s: Ok(Default::default()),
                    cpu_pressure_60s: Ok(Default::default()),
                    cpu_pressure_total_us: Ok(Default::default()),
                    cpu_time_guest_ms: Ok(Default::default()),
                    cpu_time_guest_nice_ms: Ok(Default::default()),
                    cpu_time_idle_ms: Ok(Default::default()),
                    cpu_time_iowait_ms: Ok(Default::default()),
                    cpu_time_irq_ms: Ok(Default::default()),
                    cpu_time_nice_ms: Ok(Default::default()),
                    cpu_time_softirq_ms: Ok(Default::default()),
                    cpu_time_steal_ms: Ok(Default::default()),
                    cpu_time_system_ms: Ok(Default::default()),
                    cpu_time_user_ms: Ok(Default::default()),
                    dhcp_leases: Ok(Default::default()),
                    disks: Ok(Default::default()),
                    ha_state: Ok(Default::default()),
                    ha_value: Ok(Default::default()),
                    interfaces: Ok(Default::default()),
                    io_pressure_full_10s: Ok(Default::default()),
                    io_pressure_full_300s: Ok(Default::default()),
                    io_pressure_full_60s: Ok(Default::default()),
                    io_pressure_full_total_us: Ok(Default::default()),
                    io_pressure_some_10s: Ok(Default::default()),
                    io_pressure_some_300s: Ok(Default::default()),
                    io_pressure_some_60s: Ok(Default::default()),
                    io_pressure_some_total_us: Ok(Default::default()),
                    kernel_btime: Ok(Default::default()),
                    kernel_ctxt: Ok(Default::default()),
                    kernel_processes: Ok(Default::default()),
                    kernel_processes_blocked: Ok(Default::default()),
                    kernel_processes_running: Ok(Default::default()),
                    load_average_15m: Ok(Default::default()),
                    load_average_1m: Ok(Default::default()),
                    load_average_5m: Ok(Default::default()),
                    load_average_cur: Ok(Default::default()),
                    load_average_max: Ok(Default::default()),
                    memory_active_bytes: Ok(Default::default()),
                    memory_anon_hugepages_bytes: Ok(Default::default()),
                    memory_anon_pages_bytes: Ok(Default::default()),
                    memory_available_bytes: Ok(Default::default()),
                    memory_bounce_bytes: Ok(Default::default()),
                    memory_buffers_bytes: Ok(Default::default()),
                    memory_cached_bytes: Ok(Default::default()),
                    memory_cma_free_bytes: Ok(Default::default()),
                    memory_cma_total_bytes: Ok(Default::default()),
                    memory_commit_limit_bytes: Ok(Default::default()),
                    memory_committed_as_bytes: Ok(Default::default()),
                    memory_dirty_bytes: Ok(Default::default()),
                    memory_free_bytes: Ok(Default::default()),
                    memory_high_free_bytes: Ok(Default::default()),
                    memory_high_total_bytes: Ok(Default::default()),
                    memory_hugepages_free: Ok(Default::default()),
                    memory_hugepages_rsvd: Ok(Default::default()),
                    memory_hugepages_surp: Ok(Default::default()),
                    memory_hugepages_total: Ok(Default::default()),
                    memory_hugepagesize_bytes: Ok(Default::default()),
                    memory_inactive_bytes: Ok(Default::default()),
                    memory_k_reclaimable_bytes: Ok(Default::default()),
                    memory_kernel_stack_bytes: Ok(Default::default()),
                    memory_low_free_bytes: Ok(Default::default()),
                    memory_low_total_bytes: Ok(Default::default()),
                    memory_mapped_bytes: Ok(Default::default()),
                    memory_page_tables_bytes: Ok(Default::default()),
                    memory_per_cpu_bytes: Ok(Default::default()),
                    memory_pressure_full_10s: Ok(Default::default()),
                    memory_pressure_full_300s: Ok(Default::default()),
                    memory_pressure_full_60s: Ok(Default::default()),
                    memory_pressure_full_total_us: Ok(Default::default()),
                    memory_pressure_some_10s: Ok(Default::default()),
                    memory_pressure_some_300s: Ok(Default::default()),
                    memory_pressure_some_60s: Ok(Default::default()),
                    memory_pressure_some_total_us: Ok(Default::default()),
                    memory_s_reclaimable_bytes: Ok(Default::default()),
                    memory_s_unreclaim_bytes: Ok(Default::default()),
                    memory_secondary_page_tables_bytes: Ok(Default::default()),
                    memory_shmem_bytes: Ok(Default::default()),
                    memory_shmem_hugepages_bytes: Ok(Default::default()),
                    memory_shmem_pmd_mapped_bytes: Ok(Default::default()),
                    memory_slab_bytes: Ok(Default::default()),
                    memory_swap_cached_bytes: Ok(Default::default()),
                    memory_swap_free_bytes: Ok(Default::default()),
                    memory_swap_total_bytes: Ok(Default::default()),
                    memory_total_bytes: Ok(Default::default()),
                    memory_vmalloc_chunk_bytes: Ok(Default::default()),
                    memory_vmalloc_total_bytes: Ok(Default::default()),
                    memory_vmalloc_used_bytes: Ok(Default::default()),
                    memory_writeback_bytes: Ok(Default::default()),
                    memory_writeback_tmp_bytes: Ok(Default::default()),
                    memory_z_swap_bytes: Ok(Default::default()),
                    memory_z_swapped_bytes: Ok(Default::default()),
                    mounts: Ok(Default::default()),
                    netdevs: Ok(Default::default()),
                    snmp_icmp_in_addr_mask_reps: Ok(Default::default()),
                    snmp_icmp_in_addr_masks: Ok(Default::default()),
                    snmp_icmp_in_csum_errors: Ok(Default::default()),
                    snmp_icmp_in_dest_unreachs: Ok(Default::default()),
                    snmp_icmp_in_echo_reps: Ok(Default::default()),
                    snmp_icmp_in_echos: Ok(Default::default()),
                    snmp_icmp_in_errors: Ok(Default::default()),
                    snmp_icmp_in_msgs: Ok(Default::default()),
                    snmp_icmp_in_parm_probs: Ok(Default::default()),
                    snmp_icmp_in_redirects: Ok(Default::default()),
                    snmp_icmp_in_src_quenchs: Ok(Default::default()),
                    snmp_icmp_in_time_excds: Ok(Default::default()),
                    snmp_icmp_in_timestamp_reps: Ok(Default::default()),
                    snmp_icmp_in_timestamps: Ok(Default::default()),
                    snmp_icmp_out_addr_mask_reps: Ok(Default::default()),
                    snmp_icmp_out_addr_masks: Ok(Default::default()),
                    snmp_icmp_out_dest_unreachs: Ok(Default::default()),
                    snmp_icmp_out_echo_reps: Ok(Default::default()),
                    snmp_icmp_out_echos: Ok(Default::default()),
                    snmp_icmp_out_errors: Ok(Default::default()),
                    snmp_icmp_out_msgs: Ok(Default::default()),
                    snmp_icmp_out_parm_probs: Ok(Default::default()),
                    snmp_icmp_out_redirects: Ok(Default::default()),
                    snmp_icmp_out_src_quenchs: Ok(Default::default()),
                    snmp_icmp_out_time_excds: Ok(Default::default()),
                    snmp_icmp_out_timestamp_reps: Ok(Default::default()),
                    snmp_icmp_out_timestamps: Ok(Default::default()),
                    snmp_ip_default_ttl: Ok(Default::default()),
                    snmp_ip_forw_datagrams: Ok(Default::default()),
                    snmp_ip_forwarding_enabled: Ok(Default::default()),
                    snmp_ip_frag_creates: Ok(Default::default()),
                    snmp_ip_frag_fails: Ok(Default::default()),
                    snmp_ip_frag_oks: Ok(Default::default()),
                    snmp_ip_in_addr_errors: Ok(Default::default()),
                    snmp_ip_in_delivers: Ok(Default::default()),
                    snmp_ip_in_discards: Ok(Default::default()),
                    snmp_ip_in_hdr_errors: Ok(Default::default()),
                    snmp_ip_in_receives: Ok(Default::default()),
                    snmp_ip_in_unknown_protos: Ok(Default::default()),
                    snmp_ip_out_discards: Ok(Default::default()),
                    snmp_ip_out_no_routes: Ok(Default::default()),
                    snmp_ip_out_requests: Ok(Default::default()),
                    snmp_ip_reasm_fails: Ok(Default::default()),
                    snmp_ip_reasm_oks: Ok(Default::default()),
                    snmp_ip_reasm_reqds: Ok(Default::default()),
                    snmp_ip_reasm_timeout: Ok(Default::default()),
                    snmp_tcp_active_opens: Ok(Default::default()),
                    snmp_tcp_attempt_fails: Ok(Default::default()),
                    snmp_tcp_curr_estab: Ok(Default::default()),
                    snmp_tcp_estab_resets: Ok(Default::default()),
                    snmp_tcp_in_csum_errors: Ok(Default::default()),
                    snmp_tcp_in_errs: Ok(Default::default()),
                    snmp_tcp_in_segs: Ok(Default::default()),
                    snmp_tcp_max_conn: Ok(Default::default()),
                    snmp_tcp_out_rsts: Ok(Default::default()),
                    snmp_tcp_out_segs: Ok(Default::default()),
                    snmp_tcp_passive_opens: Ok(Default::default()),
                    snmp_tcp_retrans_segs: Ok(Default::default()),
                    snmp_tcp_rto_max: Ok(Default::default()),
                    snmp_tcp_rto_min: Ok(Default::default()),
                    snmp_udp_in_datagrams: Ok(Default::default()),
                    snmp_udp_in_errors: Ok(Default::default()),
                    snmp_udp_no_ports: Ok(Default::default()),
                    snmp_udp_out_datagrams: Ok(Default::default()),
                    system_boot_time_s: Ok(Default::default()),
                    t: Err("no value supplied for t".to_string()),
                    thermals: Ok(Default::default()),
                    tunnels: Ok(Default::default()),
                    uptime_idle_ms: Ok(Default::default()),
                    uptime_total_ms: Ok(Default::default()),
                    v: Err("no value supplied for v".to_string()),
                }
            }
        }

        impl MconnSnapshot {
            pub fn bonds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotBond>>,
                T::Error: ::std::fmt::Display,
            {
                self.bonds = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bonds: {e}"));
                self
            }
            pub fn count_reclaim_failures<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count_reclaim_failures = value.try_into().map_err(|e| {
                    format!("error converting supplied value for count_reclaim_failures: {e}")
                });
                self
            }
            pub fn count_reclaimed_paths<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count_reclaimed_paths = value.try_into().map_err(|e| {
                    format!("error converting supplied value for count_reclaimed_paths: {e}")
                });
                self
            }
            pub fn count_record_failed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count_record_failed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for count_record_failed: {e}")
                });
                self
            }
            pub fn count_transmit_failures<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.count_transmit_failures = value.try_into().map_err(|e| {
                    format!("error converting supplied value for count_transmit_failures: {e}")
                });
                self
            }
            pub fn cpu_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cpu_count: {e}"));
                self
            }
            pub fn cpu_pressure_10s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_pressure_10s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_pressure_10s: {e}")
                });
                self
            }
            pub fn cpu_pressure_300s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_pressure_300s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_pressure_300s: {e}")
                });
                self
            }
            pub fn cpu_pressure_60s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_pressure_60s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_pressure_60s: {e}")
                });
                self
            }
            pub fn cpu_pressure_total_us<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_pressure_total_us = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_pressure_total_us: {e}")
                });
                self
            }
            pub fn cpu_time_guest_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_guest_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_guest_ms: {e}")
                });
                self
            }
            pub fn cpu_time_guest_nice_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_guest_nice_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_guest_nice_ms: {e}")
                });
                self
            }
            pub fn cpu_time_idle_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_idle_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_idle_ms: {e}")
                });
                self
            }
            pub fn cpu_time_iowait_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_iowait_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_iowait_ms: {e}")
                });
                self
            }
            pub fn cpu_time_irq_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_irq_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_irq_ms: {e}")
                });
                self
            }
            pub fn cpu_time_nice_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_nice_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_nice_ms: {e}")
                });
                self
            }
            pub fn cpu_time_softirq_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_softirq_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_softirq_ms: {e}")
                });
                self
            }
            pub fn cpu_time_steal_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_steal_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_steal_ms: {e}")
                });
                self
            }
            pub fn cpu_time_system_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_system_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_system_ms: {e}")
                });
                self
            }
            pub fn cpu_time_user_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.cpu_time_user_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cpu_time_user_ms: {e}")
                });
                self
            }
            pub fn dhcp_leases<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotDhcpLease>>,
                T::Error: ::std::fmt::Display,
            {
                self.dhcp_leases = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dhcp_leases: {e}"));
                self
            }
            pub fn disks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotDisk>>,
                T::Error: ::std::fmt::Display,
            {
                self.disks = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for disks: {e}"));
                self
            }
            pub fn ha_state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.ha_state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ha_state: {e}"));
                self
            }
            pub fn ha_value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.ha_value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ha_value: {e}"));
                self
            }
            pub fn interfaces<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotInterface>>,
                T::Error: ::std::fmt::Display,
            {
                self.interfaces = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for interfaces: {e}"));
                self
            }
            pub fn io_pressure_full_10s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_full_10s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_full_10s: {e}")
                });
                self
            }
            pub fn io_pressure_full_300s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_full_300s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_full_300s: {e}")
                });
                self
            }
            pub fn io_pressure_full_60s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_full_60s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_full_60s: {e}")
                });
                self
            }
            pub fn io_pressure_full_total_us<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_full_total_us = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_full_total_us: {e}")
                });
                self
            }
            pub fn io_pressure_some_10s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_some_10s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_some_10s: {e}")
                });
                self
            }
            pub fn io_pressure_some_300s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_some_300s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_some_300s: {e}")
                });
                self
            }
            pub fn io_pressure_some_60s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_some_60s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_some_60s: {e}")
                });
                self
            }
            pub fn io_pressure_some_total_us<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.io_pressure_some_total_us = value.try_into().map_err(|e| {
                    format!("error converting supplied value for io_pressure_some_total_us: {e}")
                });
                self
            }
            pub fn kernel_btime<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.kernel_btime = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kernel_btime: {e}"));
                self
            }
            pub fn kernel_ctxt<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.kernel_ctxt = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kernel_ctxt: {e}"));
                self
            }
            pub fn kernel_processes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.kernel_processes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for kernel_processes: {e}")
                });
                self
            }
            pub fn kernel_processes_blocked<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.kernel_processes_blocked = value.try_into().map_err(|e| {
                    format!("error converting supplied value for kernel_processes_blocked: {e}")
                });
                self
            }
            pub fn kernel_processes_running<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.kernel_processes_running = value.try_into().map_err(|e| {
                    format!("error converting supplied value for kernel_processes_running: {e}")
                });
                self
            }
            pub fn load_average_15m<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.load_average_15m = value.try_into().map_err(|e| {
                    format!("error converting supplied value for load_average_15m: {e}")
                });
                self
            }
            pub fn load_average_1m<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.load_average_1m = value.try_into().map_err(|e| {
                    format!("error converting supplied value for load_average_1m: {e}")
                });
                self
            }
            pub fn load_average_5m<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.load_average_5m = value.try_into().map_err(|e| {
                    format!("error converting supplied value for load_average_5m: {e}")
                });
                self
            }
            pub fn load_average_cur<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.load_average_cur = value.try_into().map_err(|e| {
                    format!("error converting supplied value for load_average_cur: {e}")
                });
                self
            }
            pub fn load_average_max<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.load_average_max = value.try_into().map_err(|e| {
                    format!("error converting supplied value for load_average_max: {e}")
                });
                self
            }
            pub fn memory_active_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_active_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_active_bytes: {e}")
                });
                self
            }
            pub fn memory_anon_hugepages_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_anon_hugepages_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_anon_hugepages_bytes: {e}")
                });
                self
            }
            pub fn memory_anon_pages_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_anon_pages_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_anon_pages_bytes: {e}")
                });
                self
            }
            pub fn memory_available_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_available_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_available_bytes: {e}")
                });
                self
            }
            pub fn memory_bounce_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_bounce_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_bounce_bytes: {e}")
                });
                self
            }
            pub fn memory_buffers_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_buffers_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_buffers_bytes: {e}")
                });
                self
            }
            pub fn memory_cached_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_cached_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_cached_bytes: {e}")
                });
                self
            }
            pub fn memory_cma_free_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_cma_free_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_cma_free_bytes: {e}")
                });
                self
            }
            pub fn memory_cma_total_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_cma_total_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_cma_total_bytes: {e}")
                });
                self
            }
            pub fn memory_commit_limit_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_commit_limit_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_commit_limit_bytes: {e}")
                });
                self
            }
            pub fn memory_committed_as_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_committed_as_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_committed_as_bytes: {e}")
                });
                self
            }
            pub fn memory_dirty_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_dirty_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_dirty_bytes: {e}")
                });
                self
            }
            pub fn memory_free_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_free_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_free_bytes: {e}")
                });
                self
            }
            pub fn memory_high_free_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_high_free_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_high_free_bytes: {e}")
                });
                self
            }
            pub fn memory_high_total_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_high_total_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_high_total_bytes: {e}")
                });
                self
            }
            pub fn memory_hugepages_free<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_hugepages_free = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_hugepages_free: {e}")
                });
                self
            }
            pub fn memory_hugepages_rsvd<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_hugepages_rsvd = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_hugepages_rsvd: {e}")
                });
                self
            }
            pub fn memory_hugepages_surp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_hugepages_surp = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_hugepages_surp: {e}")
                });
                self
            }
            pub fn memory_hugepages_total<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_hugepages_total = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_hugepages_total: {e}")
                });
                self
            }
            pub fn memory_hugepagesize_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_hugepagesize_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_hugepagesize_bytes: {e}")
                });
                self
            }
            pub fn memory_inactive_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_inactive_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_inactive_bytes: {e}")
                });
                self
            }
            pub fn memory_k_reclaimable_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_k_reclaimable_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_k_reclaimable_bytes: {e}")
                });
                self
            }
            pub fn memory_kernel_stack_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_kernel_stack_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_kernel_stack_bytes: {e}")
                });
                self
            }
            pub fn memory_low_free_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_low_free_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_low_free_bytes: {e}")
                });
                self
            }
            pub fn memory_low_total_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_low_total_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_low_total_bytes: {e}")
                });
                self
            }
            pub fn memory_mapped_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_mapped_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_mapped_bytes: {e}")
                });
                self
            }
            pub fn memory_page_tables_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_page_tables_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_page_tables_bytes: {e}")
                });
                self
            }
            pub fn memory_per_cpu_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_per_cpu_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_per_cpu_bytes: {e}")
                });
                self
            }
            pub fn memory_pressure_full_10s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_full_10s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_pressure_full_10s: {e}")
                });
                self
            }
            pub fn memory_pressure_full_300s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_full_300s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_pressure_full_300s: {e}")
                });
                self
            }
            pub fn memory_pressure_full_60s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_full_60s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_pressure_full_60s: {e}")
                });
                self
            }
            pub fn memory_pressure_full_total_us<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_full_total_us = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for memory_pressure_full_total_us: {e}"
                    )
                });
                self
            }
            pub fn memory_pressure_some_10s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_some_10s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_pressure_some_10s: {e}")
                });
                self
            }
            pub fn memory_pressure_some_300s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_some_300s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_pressure_some_300s: {e}")
                });
                self
            }
            pub fn memory_pressure_some_60s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_some_60s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_pressure_some_60s: {e}")
                });
                self
            }
            pub fn memory_pressure_some_total_us<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_pressure_some_total_us = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for memory_pressure_some_total_us: {e}"
                    )
                });
                self
            }
            pub fn memory_s_reclaimable_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_s_reclaimable_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_s_reclaimable_bytes: {e}")
                });
                self
            }
            pub fn memory_s_unreclaim_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_s_unreclaim_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_s_unreclaim_bytes: {e}")
                });
                self
            }
            pub fn memory_secondary_page_tables_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self . memory_secondary_page_tables_bytes = value . try_into () . map_err (| e | format ! ("error converting supplied value for memory_secondary_page_tables_bytes: {e}")) ;
                self
            }
            pub fn memory_shmem_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_shmem_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_shmem_bytes: {e}")
                });
                self
            }
            pub fn memory_shmem_hugepages_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_shmem_hugepages_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_shmem_hugepages_bytes: {e}")
                });
                self
            }
            pub fn memory_shmem_pmd_mapped_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_shmem_pmd_mapped_bytes = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for memory_shmem_pmd_mapped_bytes: {e}"
                    )
                });
                self
            }
            pub fn memory_slab_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_slab_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_slab_bytes: {e}")
                });
                self
            }
            pub fn memory_swap_cached_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_swap_cached_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_swap_cached_bytes: {e}")
                });
                self
            }
            pub fn memory_swap_free_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_swap_free_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_swap_free_bytes: {e}")
                });
                self
            }
            pub fn memory_swap_total_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_swap_total_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_swap_total_bytes: {e}")
                });
                self
            }
            pub fn memory_total_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_total_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_total_bytes: {e}")
                });
                self
            }
            pub fn memory_vmalloc_chunk_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_vmalloc_chunk_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_vmalloc_chunk_bytes: {e}")
                });
                self
            }
            pub fn memory_vmalloc_total_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_vmalloc_total_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_vmalloc_total_bytes: {e}")
                });
                self
            }
            pub fn memory_vmalloc_used_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_vmalloc_used_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_vmalloc_used_bytes: {e}")
                });
                self
            }
            pub fn memory_writeback_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_writeback_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_writeback_bytes: {e}")
                });
                self
            }
            pub fn memory_writeback_tmp_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_writeback_tmp_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_writeback_tmp_bytes: {e}")
                });
                self
            }
            pub fn memory_z_swap_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_z_swap_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_z_swap_bytes: {e}")
                });
                self
            }
            pub fn memory_z_swapped_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.memory_z_swapped_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for memory_z_swapped_bytes: {e}")
                });
                self
            }
            pub fn mounts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotMount>>,
                T::Error: ::std::fmt::Display,
            {
                self.mounts = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mounts: {e}"));
                self
            }
            pub fn netdevs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotNetdev>>,
                T::Error: ::std::fmt::Display,
            {
                self.netdevs = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for netdevs: {e}"));
                self
            }
            pub fn snmp_icmp_in_addr_mask_reps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_addr_mask_reps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_addr_mask_reps: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_addr_masks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_addr_masks = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_addr_masks: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_csum_errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_csum_errors = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_csum_errors: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_dest_unreachs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_dest_unreachs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_dest_unreachs: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_echo_reps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_echo_reps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_echo_reps: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_echos<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_echos = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_echos: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_errors = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_errors: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_msgs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_msgs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_msgs: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_parm_probs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_parm_probs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_parm_probs: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_redirects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_redirects = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_redirects: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_src_quenchs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_src_quenchs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_src_quenchs: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_time_excds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_time_excds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_time_excds: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_timestamp_reps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_timestamp_reps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_timestamp_reps: {e}")
                });
                self
            }
            pub fn snmp_icmp_in_timestamps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_in_timestamps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_in_timestamps: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_addr_mask_reps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_addr_mask_reps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_addr_mask_reps: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_addr_masks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_addr_masks = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_addr_masks: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_dest_unreachs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_dest_unreachs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_dest_unreachs: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_echo_reps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_echo_reps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_echo_reps: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_echos<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_echos = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_echos: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_errors = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_errors: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_msgs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_msgs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_msgs: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_parm_probs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_parm_probs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_parm_probs: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_redirects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_redirects = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_redirects: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_src_quenchs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_src_quenchs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_src_quenchs: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_time_excds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_time_excds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_time_excds: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_timestamp_reps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_timestamp_reps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_timestamp_reps: {e}")
                });
                self
            }
            pub fn snmp_icmp_out_timestamps<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_icmp_out_timestamps = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_icmp_out_timestamps: {e}")
                });
                self
            }
            pub fn snmp_ip_default_ttl<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_default_ttl = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_default_ttl: {e}")
                });
                self
            }
            pub fn snmp_ip_forw_datagrams<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_forw_datagrams = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_forw_datagrams: {e}")
                });
                self
            }
            pub fn snmp_ip_forwarding_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_forwarding_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_forwarding_enabled: {e}")
                });
                self
            }
            pub fn snmp_ip_frag_creates<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_frag_creates = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_frag_creates: {e}")
                });
                self
            }
            pub fn snmp_ip_frag_fails<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_frag_fails = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_frag_fails: {e}")
                });
                self
            }
            pub fn snmp_ip_frag_oks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_frag_oks = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_frag_oks: {e}")
                });
                self
            }
            pub fn snmp_ip_in_addr_errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_in_addr_errors = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_in_addr_errors: {e}")
                });
                self
            }
            pub fn snmp_ip_in_delivers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_in_delivers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_in_delivers: {e}")
                });
                self
            }
            pub fn snmp_ip_in_discards<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_in_discards = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_in_discards: {e}")
                });
                self
            }
            pub fn snmp_ip_in_hdr_errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_in_hdr_errors = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_in_hdr_errors: {e}")
                });
                self
            }
            pub fn snmp_ip_in_receives<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_in_receives = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_in_receives: {e}")
                });
                self
            }
            pub fn snmp_ip_in_unknown_protos<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_in_unknown_protos = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_in_unknown_protos: {e}")
                });
                self
            }
            pub fn snmp_ip_out_discards<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_out_discards = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_out_discards: {e}")
                });
                self
            }
            pub fn snmp_ip_out_no_routes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_out_no_routes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_out_no_routes: {e}")
                });
                self
            }
            pub fn snmp_ip_out_requests<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_out_requests = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_out_requests: {e}")
                });
                self
            }
            pub fn snmp_ip_reasm_fails<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_reasm_fails = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_reasm_fails: {e}")
                });
                self
            }
            pub fn snmp_ip_reasm_oks<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_reasm_oks = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_reasm_oks: {e}")
                });
                self
            }
            pub fn snmp_ip_reasm_reqds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_reasm_reqds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_reasm_reqds: {e}")
                });
                self
            }
            pub fn snmp_ip_reasm_timeout<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_ip_reasm_timeout = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_ip_reasm_timeout: {e}")
                });
                self
            }
            pub fn snmp_tcp_active_opens<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_active_opens = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_active_opens: {e}")
                });
                self
            }
            pub fn snmp_tcp_attempt_fails<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_attempt_fails = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_attempt_fails: {e}")
                });
                self
            }
            pub fn snmp_tcp_curr_estab<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_curr_estab = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_curr_estab: {e}")
                });
                self
            }
            pub fn snmp_tcp_estab_resets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_estab_resets = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_estab_resets: {e}")
                });
                self
            }
            pub fn snmp_tcp_in_csum_errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_in_csum_errors = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_in_csum_errors: {e}")
                });
                self
            }
            pub fn snmp_tcp_in_errs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_in_errs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_in_errs: {e}")
                });
                self
            }
            pub fn snmp_tcp_in_segs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_in_segs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_in_segs: {e}")
                });
                self
            }
            pub fn snmp_tcp_max_conn<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_max_conn = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_max_conn: {e}")
                });
                self
            }
            pub fn snmp_tcp_out_rsts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_out_rsts = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_out_rsts: {e}")
                });
                self
            }
            pub fn snmp_tcp_out_segs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_out_segs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_out_segs: {e}")
                });
                self
            }
            pub fn snmp_tcp_passive_opens<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_passive_opens = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_passive_opens: {e}")
                });
                self
            }
            pub fn snmp_tcp_retrans_segs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_retrans_segs = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_retrans_segs: {e}")
                });
                self
            }
            pub fn snmp_tcp_rto_max<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_rto_max = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_rto_max: {e}")
                });
                self
            }
            pub fn snmp_tcp_rto_min<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_tcp_rto_min = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_tcp_rto_min: {e}")
                });
                self
            }
            pub fn snmp_udp_in_datagrams<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_udp_in_datagrams = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_udp_in_datagrams: {e}")
                });
                self
            }
            pub fn snmp_udp_in_errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_udp_in_errors = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_udp_in_errors: {e}")
                });
                self
            }
            pub fn snmp_udp_no_ports<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_udp_no_ports = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_udp_no_ports: {e}")
                });
                self
            }
            pub fn snmp_udp_out_datagrams<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.snmp_udp_out_datagrams = value.try_into().map_err(|e| {
                    format!("error converting supplied value for snmp_udp_out_datagrams: {e}")
                });
                self
            }
            pub fn system_boot_time_s<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.system_boot_time_s = value.try_into().map_err(|e| {
                    format!("error converting supplied value for system_boot_time_s: {e}")
                });
                self
            }
            pub fn t<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.t = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for t: {e}"));
                self
            }
            pub fn thermals<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotThermal>>,
                T::Error: ::std::fmt::Display,
            {
                self.thermals = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for thermals: {e}"));
                self
            }
            pub fn tunnels<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotTunnel>>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnels = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnels: {e}"));
                self
            }
            pub fn uptime_idle_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.uptime_idle_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for uptime_idle_ms: {e}")
                });
                self
            }
            pub fn uptime_total_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.uptime_total_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for uptime_total_ms: {e}")
                });
                self
            }
            pub fn v<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.v = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for v: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshot> for super::MconnSnapshot {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshot,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bonds: value.bonds?,
                    count_reclaim_failures: value.count_reclaim_failures?,
                    count_reclaimed_paths: value.count_reclaimed_paths?,
                    count_record_failed: value.count_record_failed?,
                    count_transmit_failures: value.count_transmit_failures?,
                    cpu_count: value.cpu_count?,
                    cpu_pressure_10s: value.cpu_pressure_10s?,
                    cpu_pressure_300s: value.cpu_pressure_300s?,
                    cpu_pressure_60s: value.cpu_pressure_60s?,
                    cpu_pressure_total_us: value.cpu_pressure_total_us?,
                    cpu_time_guest_ms: value.cpu_time_guest_ms?,
                    cpu_time_guest_nice_ms: value.cpu_time_guest_nice_ms?,
                    cpu_time_idle_ms: value.cpu_time_idle_ms?,
                    cpu_time_iowait_ms: value.cpu_time_iowait_ms?,
                    cpu_time_irq_ms: value.cpu_time_irq_ms?,
                    cpu_time_nice_ms: value.cpu_time_nice_ms?,
                    cpu_time_softirq_ms: value.cpu_time_softirq_ms?,
                    cpu_time_steal_ms: value.cpu_time_steal_ms?,
                    cpu_time_system_ms: value.cpu_time_system_ms?,
                    cpu_time_user_ms: value.cpu_time_user_ms?,
                    dhcp_leases: value.dhcp_leases?,
                    disks: value.disks?,
                    ha_state: value.ha_state?,
                    ha_value: value.ha_value?,
                    interfaces: value.interfaces?,
                    io_pressure_full_10s: value.io_pressure_full_10s?,
                    io_pressure_full_300s: value.io_pressure_full_300s?,
                    io_pressure_full_60s: value.io_pressure_full_60s?,
                    io_pressure_full_total_us: value.io_pressure_full_total_us?,
                    io_pressure_some_10s: value.io_pressure_some_10s?,
                    io_pressure_some_300s: value.io_pressure_some_300s?,
                    io_pressure_some_60s: value.io_pressure_some_60s?,
                    io_pressure_some_total_us: value.io_pressure_some_total_us?,
                    kernel_btime: value.kernel_btime?,
                    kernel_ctxt: value.kernel_ctxt?,
                    kernel_processes: value.kernel_processes?,
                    kernel_processes_blocked: value.kernel_processes_blocked?,
                    kernel_processes_running: value.kernel_processes_running?,
                    load_average_15m: value.load_average_15m?,
                    load_average_1m: value.load_average_1m?,
                    load_average_5m: value.load_average_5m?,
                    load_average_cur: value.load_average_cur?,
                    load_average_max: value.load_average_max?,
                    memory_active_bytes: value.memory_active_bytes?,
                    memory_anon_hugepages_bytes: value.memory_anon_hugepages_bytes?,
                    memory_anon_pages_bytes: value.memory_anon_pages_bytes?,
                    memory_available_bytes: value.memory_available_bytes?,
                    memory_bounce_bytes: value.memory_bounce_bytes?,
                    memory_buffers_bytes: value.memory_buffers_bytes?,
                    memory_cached_bytes: value.memory_cached_bytes?,
                    memory_cma_free_bytes: value.memory_cma_free_bytes?,
                    memory_cma_total_bytes: value.memory_cma_total_bytes?,
                    memory_commit_limit_bytes: value.memory_commit_limit_bytes?,
                    memory_committed_as_bytes: value.memory_committed_as_bytes?,
                    memory_dirty_bytes: value.memory_dirty_bytes?,
                    memory_free_bytes: value.memory_free_bytes?,
                    memory_high_free_bytes: value.memory_high_free_bytes?,
                    memory_high_total_bytes: value.memory_high_total_bytes?,
                    memory_hugepages_free: value.memory_hugepages_free?,
                    memory_hugepages_rsvd: value.memory_hugepages_rsvd?,
                    memory_hugepages_surp: value.memory_hugepages_surp?,
                    memory_hugepages_total: value.memory_hugepages_total?,
                    memory_hugepagesize_bytes: value.memory_hugepagesize_bytes?,
                    memory_inactive_bytes: value.memory_inactive_bytes?,
                    memory_k_reclaimable_bytes: value.memory_k_reclaimable_bytes?,
                    memory_kernel_stack_bytes: value.memory_kernel_stack_bytes?,
                    memory_low_free_bytes: value.memory_low_free_bytes?,
                    memory_low_total_bytes: value.memory_low_total_bytes?,
                    memory_mapped_bytes: value.memory_mapped_bytes?,
                    memory_page_tables_bytes: value.memory_page_tables_bytes?,
                    memory_per_cpu_bytes: value.memory_per_cpu_bytes?,
                    memory_pressure_full_10s: value.memory_pressure_full_10s?,
                    memory_pressure_full_300s: value.memory_pressure_full_300s?,
                    memory_pressure_full_60s: value.memory_pressure_full_60s?,
                    memory_pressure_full_total_us: value.memory_pressure_full_total_us?,
                    memory_pressure_some_10s: value.memory_pressure_some_10s?,
                    memory_pressure_some_300s: value.memory_pressure_some_300s?,
                    memory_pressure_some_60s: value.memory_pressure_some_60s?,
                    memory_pressure_some_total_us: value.memory_pressure_some_total_us?,
                    memory_s_reclaimable_bytes: value.memory_s_reclaimable_bytes?,
                    memory_s_unreclaim_bytes: value.memory_s_unreclaim_bytes?,
                    memory_secondary_page_tables_bytes: value.memory_secondary_page_tables_bytes?,
                    memory_shmem_bytes: value.memory_shmem_bytes?,
                    memory_shmem_hugepages_bytes: value.memory_shmem_hugepages_bytes?,
                    memory_shmem_pmd_mapped_bytes: value.memory_shmem_pmd_mapped_bytes?,
                    memory_slab_bytes: value.memory_slab_bytes?,
                    memory_swap_cached_bytes: value.memory_swap_cached_bytes?,
                    memory_swap_free_bytes: value.memory_swap_free_bytes?,
                    memory_swap_total_bytes: value.memory_swap_total_bytes?,
                    memory_total_bytes: value.memory_total_bytes?,
                    memory_vmalloc_chunk_bytes: value.memory_vmalloc_chunk_bytes?,
                    memory_vmalloc_total_bytes: value.memory_vmalloc_total_bytes?,
                    memory_vmalloc_used_bytes: value.memory_vmalloc_used_bytes?,
                    memory_writeback_bytes: value.memory_writeback_bytes?,
                    memory_writeback_tmp_bytes: value.memory_writeback_tmp_bytes?,
                    memory_z_swap_bytes: value.memory_z_swap_bytes?,
                    memory_z_swapped_bytes: value.memory_z_swapped_bytes?,
                    mounts: value.mounts?,
                    netdevs: value.netdevs?,
                    snmp_icmp_in_addr_mask_reps: value.snmp_icmp_in_addr_mask_reps?,
                    snmp_icmp_in_addr_masks: value.snmp_icmp_in_addr_masks?,
                    snmp_icmp_in_csum_errors: value.snmp_icmp_in_csum_errors?,
                    snmp_icmp_in_dest_unreachs: value.snmp_icmp_in_dest_unreachs?,
                    snmp_icmp_in_echo_reps: value.snmp_icmp_in_echo_reps?,
                    snmp_icmp_in_echos: value.snmp_icmp_in_echos?,
                    snmp_icmp_in_errors: value.snmp_icmp_in_errors?,
                    snmp_icmp_in_msgs: value.snmp_icmp_in_msgs?,
                    snmp_icmp_in_parm_probs: value.snmp_icmp_in_parm_probs?,
                    snmp_icmp_in_redirects: value.snmp_icmp_in_redirects?,
                    snmp_icmp_in_src_quenchs: value.snmp_icmp_in_src_quenchs?,
                    snmp_icmp_in_time_excds: value.snmp_icmp_in_time_excds?,
                    snmp_icmp_in_timestamp_reps: value.snmp_icmp_in_timestamp_reps?,
                    snmp_icmp_in_timestamps: value.snmp_icmp_in_timestamps?,
                    snmp_icmp_out_addr_mask_reps: value.snmp_icmp_out_addr_mask_reps?,
                    snmp_icmp_out_addr_masks: value.snmp_icmp_out_addr_masks?,
                    snmp_icmp_out_dest_unreachs: value.snmp_icmp_out_dest_unreachs?,
                    snmp_icmp_out_echo_reps: value.snmp_icmp_out_echo_reps?,
                    snmp_icmp_out_echos: value.snmp_icmp_out_echos?,
                    snmp_icmp_out_errors: value.snmp_icmp_out_errors?,
                    snmp_icmp_out_msgs: value.snmp_icmp_out_msgs?,
                    snmp_icmp_out_parm_probs: value.snmp_icmp_out_parm_probs?,
                    snmp_icmp_out_redirects: value.snmp_icmp_out_redirects?,
                    snmp_icmp_out_src_quenchs: value.snmp_icmp_out_src_quenchs?,
                    snmp_icmp_out_time_excds: value.snmp_icmp_out_time_excds?,
                    snmp_icmp_out_timestamp_reps: value.snmp_icmp_out_timestamp_reps?,
                    snmp_icmp_out_timestamps: value.snmp_icmp_out_timestamps?,
                    snmp_ip_default_ttl: value.snmp_ip_default_ttl?,
                    snmp_ip_forw_datagrams: value.snmp_ip_forw_datagrams?,
                    snmp_ip_forwarding_enabled: value.snmp_ip_forwarding_enabled?,
                    snmp_ip_frag_creates: value.snmp_ip_frag_creates?,
                    snmp_ip_frag_fails: value.snmp_ip_frag_fails?,
                    snmp_ip_frag_oks: value.snmp_ip_frag_oks?,
                    snmp_ip_in_addr_errors: value.snmp_ip_in_addr_errors?,
                    snmp_ip_in_delivers: value.snmp_ip_in_delivers?,
                    snmp_ip_in_discards: value.snmp_ip_in_discards?,
                    snmp_ip_in_hdr_errors: value.snmp_ip_in_hdr_errors?,
                    snmp_ip_in_receives: value.snmp_ip_in_receives?,
                    snmp_ip_in_unknown_protos: value.snmp_ip_in_unknown_protos?,
                    snmp_ip_out_discards: value.snmp_ip_out_discards?,
                    snmp_ip_out_no_routes: value.snmp_ip_out_no_routes?,
                    snmp_ip_out_requests: value.snmp_ip_out_requests?,
                    snmp_ip_reasm_fails: value.snmp_ip_reasm_fails?,
                    snmp_ip_reasm_oks: value.snmp_ip_reasm_oks?,
                    snmp_ip_reasm_reqds: value.snmp_ip_reasm_reqds?,
                    snmp_ip_reasm_timeout: value.snmp_ip_reasm_timeout?,
                    snmp_tcp_active_opens: value.snmp_tcp_active_opens?,
                    snmp_tcp_attempt_fails: value.snmp_tcp_attempt_fails?,
                    snmp_tcp_curr_estab: value.snmp_tcp_curr_estab?,
                    snmp_tcp_estab_resets: value.snmp_tcp_estab_resets?,
                    snmp_tcp_in_csum_errors: value.snmp_tcp_in_csum_errors?,
                    snmp_tcp_in_errs: value.snmp_tcp_in_errs?,
                    snmp_tcp_in_segs: value.snmp_tcp_in_segs?,
                    snmp_tcp_max_conn: value.snmp_tcp_max_conn?,
                    snmp_tcp_out_rsts: value.snmp_tcp_out_rsts?,
                    snmp_tcp_out_segs: value.snmp_tcp_out_segs?,
                    snmp_tcp_passive_opens: value.snmp_tcp_passive_opens?,
                    snmp_tcp_retrans_segs: value.snmp_tcp_retrans_segs?,
                    snmp_tcp_rto_max: value.snmp_tcp_rto_max?,
                    snmp_tcp_rto_min: value.snmp_tcp_rto_min?,
                    snmp_udp_in_datagrams: value.snmp_udp_in_datagrams?,
                    snmp_udp_in_errors: value.snmp_udp_in_errors?,
                    snmp_udp_no_ports: value.snmp_udp_no_ports?,
                    snmp_udp_out_datagrams: value.snmp_udp_out_datagrams?,
                    system_boot_time_s: value.system_boot_time_s?,
                    t: value.t?,
                    thermals: value.thermals?,
                    tunnels: value.tunnels?,
                    uptime_idle_ms: value.uptime_idle_ms?,
                    uptime_total_ms: value.uptime_total_ms?,
                    v: value.v?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshot> for MconnSnapshot {
            fn from(value: super::MconnSnapshot) -> Self {
                Self {
                    bonds: Ok(value.bonds),
                    count_reclaim_failures: Ok(value.count_reclaim_failures),
                    count_reclaimed_paths: Ok(value.count_reclaimed_paths),
                    count_record_failed: Ok(value.count_record_failed),
                    count_transmit_failures: Ok(value.count_transmit_failures),
                    cpu_count: Ok(value.cpu_count),
                    cpu_pressure_10s: Ok(value.cpu_pressure_10s),
                    cpu_pressure_300s: Ok(value.cpu_pressure_300s),
                    cpu_pressure_60s: Ok(value.cpu_pressure_60s),
                    cpu_pressure_total_us: Ok(value.cpu_pressure_total_us),
                    cpu_time_guest_ms: Ok(value.cpu_time_guest_ms),
                    cpu_time_guest_nice_ms: Ok(value.cpu_time_guest_nice_ms),
                    cpu_time_idle_ms: Ok(value.cpu_time_idle_ms),
                    cpu_time_iowait_ms: Ok(value.cpu_time_iowait_ms),
                    cpu_time_irq_ms: Ok(value.cpu_time_irq_ms),
                    cpu_time_nice_ms: Ok(value.cpu_time_nice_ms),
                    cpu_time_softirq_ms: Ok(value.cpu_time_softirq_ms),
                    cpu_time_steal_ms: Ok(value.cpu_time_steal_ms),
                    cpu_time_system_ms: Ok(value.cpu_time_system_ms),
                    cpu_time_user_ms: Ok(value.cpu_time_user_ms),
                    dhcp_leases: Ok(value.dhcp_leases),
                    disks: Ok(value.disks),
                    ha_state: Ok(value.ha_state),
                    ha_value: Ok(value.ha_value),
                    interfaces: Ok(value.interfaces),
                    io_pressure_full_10s: Ok(value.io_pressure_full_10s),
                    io_pressure_full_300s: Ok(value.io_pressure_full_300s),
                    io_pressure_full_60s: Ok(value.io_pressure_full_60s),
                    io_pressure_full_total_us: Ok(value.io_pressure_full_total_us),
                    io_pressure_some_10s: Ok(value.io_pressure_some_10s),
                    io_pressure_some_300s: Ok(value.io_pressure_some_300s),
                    io_pressure_some_60s: Ok(value.io_pressure_some_60s),
                    io_pressure_some_total_us: Ok(value.io_pressure_some_total_us),
                    kernel_btime: Ok(value.kernel_btime),
                    kernel_ctxt: Ok(value.kernel_ctxt),
                    kernel_processes: Ok(value.kernel_processes),
                    kernel_processes_blocked: Ok(value.kernel_processes_blocked),
                    kernel_processes_running: Ok(value.kernel_processes_running),
                    load_average_15m: Ok(value.load_average_15m),
                    load_average_1m: Ok(value.load_average_1m),
                    load_average_5m: Ok(value.load_average_5m),
                    load_average_cur: Ok(value.load_average_cur),
                    load_average_max: Ok(value.load_average_max),
                    memory_active_bytes: Ok(value.memory_active_bytes),
                    memory_anon_hugepages_bytes: Ok(value.memory_anon_hugepages_bytes),
                    memory_anon_pages_bytes: Ok(value.memory_anon_pages_bytes),
                    memory_available_bytes: Ok(value.memory_available_bytes),
                    memory_bounce_bytes: Ok(value.memory_bounce_bytes),
                    memory_buffers_bytes: Ok(value.memory_buffers_bytes),
                    memory_cached_bytes: Ok(value.memory_cached_bytes),
                    memory_cma_free_bytes: Ok(value.memory_cma_free_bytes),
                    memory_cma_total_bytes: Ok(value.memory_cma_total_bytes),
                    memory_commit_limit_bytes: Ok(value.memory_commit_limit_bytes),
                    memory_committed_as_bytes: Ok(value.memory_committed_as_bytes),
                    memory_dirty_bytes: Ok(value.memory_dirty_bytes),
                    memory_free_bytes: Ok(value.memory_free_bytes),
                    memory_high_free_bytes: Ok(value.memory_high_free_bytes),
                    memory_high_total_bytes: Ok(value.memory_high_total_bytes),
                    memory_hugepages_free: Ok(value.memory_hugepages_free),
                    memory_hugepages_rsvd: Ok(value.memory_hugepages_rsvd),
                    memory_hugepages_surp: Ok(value.memory_hugepages_surp),
                    memory_hugepages_total: Ok(value.memory_hugepages_total),
                    memory_hugepagesize_bytes: Ok(value.memory_hugepagesize_bytes),
                    memory_inactive_bytes: Ok(value.memory_inactive_bytes),
                    memory_k_reclaimable_bytes: Ok(value.memory_k_reclaimable_bytes),
                    memory_kernel_stack_bytes: Ok(value.memory_kernel_stack_bytes),
                    memory_low_free_bytes: Ok(value.memory_low_free_bytes),
                    memory_low_total_bytes: Ok(value.memory_low_total_bytes),
                    memory_mapped_bytes: Ok(value.memory_mapped_bytes),
                    memory_page_tables_bytes: Ok(value.memory_page_tables_bytes),
                    memory_per_cpu_bytes: Ok(value.memory_per_cpu_bytes),
                    memory_pressure_full_10s: Ok(value.memory_pressure_full_10s),
                    memory_pressure_full_300s: Ok(value.memory_pressure_full_300s),
                    memory_pressure_full_60s: Ok(value.memory_pressure_full_60s),
                    memory_pressure_full_total_us: Ok(value.memory_pressure_full_total_us),
                    memory_pressure_some_10s: Ok(value.memory_pressure_some_10s),
                    memory_pressure_some_300s: Ok(value.memory_pressure_some_300s),
                    memory_pressure_some_60s: Ok(value.memory_pressure_some_60s),
                    memory_pressure_some_total_us: Ok(value.memory_pressure_some_total_us),
                    memory_s_reclaimable_bytes: Ok(value.memory_s_reclaimable_bytes),
                    memory_s_unreclaim_bytes: Ok(value.memory_s_unreclaim_bytes),
                    memory_secondary_page_tables_bytes: Ok(value.memory_secondary_page_tables_bytes),
                    memory_shmem_bytes: Ok(value.memory_shmem_bytes),
                    memory_shmem_hugepages_bytes: Ok(value.memory_shmem_hugepages_bytes),
                    memory_shmem_pmd_mapped_bytes: Ok(value.memory_shmem_pmd_mapped_bytes),
                    memory_slab_bytes: Ok(value.memory_slab_bytes),
                    memory_swap_cached_bytes: Ok(value.memory_swap_cached_bytes),
                    memory_swap_free_bytes: Ok(value.memory_swap_free_bytes),
                    memory_swap_total_bytes: Ok(value.memory_swap_total_bytes),
                    memory_total_bytes: Ok(value.memory_total_bytes),
                    memory_vmalloc_chunk_bytes: Ok(value.memory_vmalloc_chunk_bytes),
                    memory_vmalloc_total_bytes: Ok(value.memory_vmalloc_total_bytes),
                    memory_vmalloc_used_bytes: Ok(value.memory_vmalloc_used_bytes),
                    memory_writeback_bytes: Ok(value.memory_writeback_bytes),
                    memory_writeback_tmp_bytes: Ok(value.memory_writeback_tmp_bytes),
                    memory_z_swap_bytes: Ok(value.memory_z_swap_bytes),
                    memory_z_swapped_bytes: Ok(value.memory_z_swapped_bytes),
                    mounts: Ok(value.mounts),
                    netdevs: Ok(value.netdevs),
                    snmp_icmp_in_addr_mask_reps: Ok(value.snmp_icmp_in_addr_mask_reps),
                    snmp_icmp_in_addr_masks: Ok(value.snmp_icmp_in_addr_masks),
                    snmp_icmp_in_csum_errors: Ok(value.snmp_icmp_in_csum_errors),
                    snmp_icmp_in_dest_unreachs: Ok(value.snmp_icmp_in_dest_unreachs),
                    snmp_icmp_in_echo_reps: Ok(value.snmp_icmp_in_echo_reps),
                    snmp_icmp_in_echos: Ok(value.snmp_icmp_in_echos),
                    snmp_icmp_in_errors: Ok(value.snmp_icmp_in_errors),
                    snmp_icmp_in_msgs: Ok(value.snmp_icmp_in_msgs),
                    snmp_icmp_in_parm_probs: Ok(value.snmp_icmp_in_parm_probs),
                    snmp_icmp_in_redirects: Ok(value.snmp_icmp_in_redirects),
                    snmp_icmp_in_src_quenchs: Ok(value.snmp_icmp_in_src_quenchs),
                    snmp_icmp_in_time_excds: Ok(value.snmp_icmp_in_time_excds),
                    snmp_icmp_in_timestamp_reps: Ok(value.snmp_icmp_in_timestamp_reps),
                    snmp_icmp_in_timestamps: Ok(value.snmp_icmp_in_timestamps),
                    snmp_icmp_out_addr_mask_reps: Ok(value.snmp_icmp_out_addr_mask_reps),
                    snmp_icmp_out_addr_masks: Ok(value.snmp_icmp_out_addr_masks),
                    snmp_icmp_out_dest_unreachs: Ok(value.snmp_icmp_out_dest_unreachs),
                    snmp_icmp_out_echo_reps: Ok(value.snmp_icmp_out_echo_reps),
                    snmp_icmp_out_echos: Ok(value.snmp_icmp_out_echos),
                    snmp_icmp_out_errors: Ok(value.snmp_icmp_out_errors),
                    snmp_icmp_out_msgs: Ok(value.snmp_icmp_out_msgs),
                    snmp_icmp_out_parm_probs: Ok(value.snmp_icmp_out_parm_probs),
                    snmp_icmp_out_redirects: Ok(value.snmp_icmp_out_redirects),
                    snmp_icmp_out_src_quenchs: Ok(value.snmp_icmp_out_src_quenchs),
                    snmp_icmp_out_time_excds: Ok(value.snmp_icmp_out_time_excds),
                    snmp_icmp_out_timestamp_reps: Ok(value.snmp_icmp_out_timestamp_reps),
                    snmp_icmp_out_timestamps: Ok(value.snmp_icmp_out_timestamps),
                    snmp_ip_default_ttl: Ok(value.snmp_ip_default_ttl),
                    snmp_ip_forw_datagrams: Ok(value.snmp_ip_forw_datagrams),
                    snmp_ip_forwarding_enabled: Ok(value.snmp_ip_forwarding_enabled),
                    snmp_ip_frag_creates: Ok(value.snmp_ip_frag_creates),
                    snmp_ip_frag_fails: Ok(value.snmp_ip_frag_fails),
                    snmp_ip_frag_oks: Ok(value.snmp_ip_frag_oks),
                    snmp_ip_in_addr_errors: Ok(value.snmp_ip_in_addr_errors),
                    snmp_ip_in_delivers: Ok(value.snmp_ip_in_delivers),
                    snmp_ip_in_discards: Ok(value.snmp_ip_in_discards),
                    snmp_ip_in_hdr_errors: Ok(value.snmp_ip_in_hdr_errors),
                    snmp_ip_in_receives: Ok(value.snmp_ip_in_receives),
                    snmp_ip_in_unknown_protos: Ok(value.snmp_ip_in_unknown_protos),
                    snmp_ip_out_discards: Ok(value.snmp_ip_out_discards),
                    snmp_ip_out_no_routes: Ok(value.snmp_ip_out_no_routes),
                    snmp_ip_out_requests: Ok(value.snmp_ip_out_requests),
                    snmp_ip_reasm_fails: Ok(value.snmp_ip_reasm_fails),
                    snmp_ip_reasm_oks: Ok(value.snmp_ip_reasm_oks),
                    snmp_ip_reasm_reqds: Ok(value.snmp_ip_reasm_reqds),
                    snmp_ip_reasm_timeout: Ok(value.snmp_ip_reasm_timeout),
                    snmp_tcp_active_opens: Ok(value.snmp_tcp_active_opens),
                    snmp_tcp_attempt_fails: Ok(value.snmp_tcp_attempt_fails),
                    snmp_tcp_curr_estab: Ok(value.snmp_tcp_curr_estab),
                    snmp_tcp_estab_resets: Ok(value.snmp_tcp_estab_resets),
                    snmp_tcp_in_csum_errors: Ok(value.snmp_tcp_in_csum_errors),
                    snmp_tcp_in_errs: Ok(value.snmp_tcp_in_errs),
                    snmp_tcp_in_segs: Ok(value.snmp_tcp_in_segs),
                    snmp_tcp_max_conn: Ok(value.snmp_tcp_max_conn),
                    snmp_tcp_out_rsts: Ok(value.snmp_tcp_out_rsts),
                    snmp_tcp_out_segs: Ok(value.snmp_tcp_out_segs),
                    snmp_tcp_passive_opens: Ok(value.snmp_tcp_passive_opens),
                    snmp_tcp_retrans_segs: Ok(value.snmp_tcp_retrans_segs),
                    snmp_tcp_rto_max: Ok(value.snmp_tcp_rto_max),
                    snmp_tcp_rto_min: Ok(value.snmp_tcp_rto_min),
                    snmp_udp_in_datagrams: Ok(value.snmp_udp_in_datagrams),
                    snmp_udp_in_errors: Ok(value.snmp_udp_in_errors),
                    snmp_udp_no_ports: Ok(value.snmp_udp_no_ports),
                    snmp_udp_out_datagrams: Ok(value.snmp_udp_out_datagrams),
                    system_boot_time_s: Ok(value.system_boot_time_s),
                    t: Ok(value.t),
                    thermals: Ok(value.thermals),
                    tunnels: Ok(value.tunnels),
                    uptime_idle_ms: Ok(value.uptime_idle_ms),
                    uptime_total_ms: Ok(value.uptime_total_ms),
                    v: Ok(value.v),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotBond {
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            status: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotBond {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                    status: Err("no value supplied for status".to_string()),
                }
            }
        }

        impl MconnSnapshotBond {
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
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotBond> for super::MconnSnapshotBond {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotBond,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    status: value.status?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotBond> for MconnSnapshotBond {
            fn from(value: super::MconnSnapshotBond) -> Self {
                Self {
                    name: Ok(value.name),
                    status: Ok(value.status),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotDhcpLease {
            client_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            expiry_time: ::std::result::Result<f64, ::std::string::String>,
            hostname: ::std::result::Result<::std::string::String, ::std::string::String>,
            interface_name: ::std::result::Result<::std::string::String, ::std::string::String>,
            ip_address: ::std::result::Result<::std::string::String, ::std::string::String>,
            mac_address: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotDhcpLease {
            fn default() -> Self {
                Self {
                    client_id: Err("no value supplied for client_id".to_string()),
                    connector_id: Ok(Default::default()),
                    expiry_time: Err("no value supplied for expiry_time".to_string()),
                    hostname: Err("no value supplied for hostname".to_string()),
                    interface_name: Err("no value supplied for interface_name".to_string()),
                    ip_address: Err("no value supplied for ip_address".to_string()),
                    mac_address: Err("no value supplied for mac_address".to_string()),
                }
            }
        }

        impl MconnSnapshotDhcpLease {
            pub fn client_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.client_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for client_id: {e}"));
                self
            }
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn expiry_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.expiry_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expiry_time: {e}"));
                self
            }
            pub fn hostname<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.hostname = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostname: {e}"));
                self
            }
            pub fn interface_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.interface_name = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interface_name: {e}")
                });
                self
            }
            pub fn ip_address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_address = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip_address: {e}"));
                self
            }
            pub fn mac_address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.mac_address = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mac_address: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotDhcpLease> for super::MconnSnapshotDhcpLease {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotDhcpLease,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    client_id: value.client_id?,
                    connector_id: value.connector_id?,
                    expiry_time: value.expiry_time?,
                    hostname: value.hostname?,
                    interface_name: value.interface_name?,
                    ip_address: value.ip_address?,
                    mac_address: value.mac_address?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotDhcpLease> for MconnSnapshotDhcpLease {
            fn from(value: super::MconnSnapshotDhcpLease) -> Self {
                Self {
                    client_id: Ok(value.client_id),
                    connector_id: Ok(value.connector_id),
                    expiry_time: Ok(value.expiry_time),
                    hostname: Ok(value.hostname),
                    interface_name: Ok(value.interface_name),
                    ip_address: Ok(value.ip_address),
                    mac_address: Ok(value.mac_address),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotDisk {
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            discards: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            discards_merged:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            flushes: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            in_progress: ::std::result::Result<f64, ::std::string::String>,
            major: ::std::result::Result<f64, ::std::string::String>,
            merged: ::std::result::Result<f64, ::std::string::String>,
            minor: ::std::result::Result<f64, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            reads: ::std::result::Result<f64, ::std::string::String>,
            sectors_discarded:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            sectors_read: ::std::result::Result<f64, ::std::string::String>,
            sectors_written: ::std::result::Result<f64, ::std::string::String>,
            time_discarding_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            time_flushing_ms:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            time_in_progress_ms: ::std::result::Result<f64, ::std::string::String>,
            time_reading_ms: ::std::result::Result<f64, ::std::string::String>,
            time_writing_ms: ::std::result::Result<f64, ::std::string::String>,
            weighted_time_in_progress_ms: ::std::result::Result<f64, ::std::string::String>,
            writes: ::std::result::Result<f64, ::std::string::String>,
            writes_merged: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotDisk {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    discards: Ok(Default::default()),
                    discards_merged: Ok(Default::default()),
                    flushes: Ok(Default::default()),
                    in_progress: Err("no value supplied for in_progress".to_string()),
                    major: Err("no value supplied for major".to_string()),
                    merged: Err("no value supplied for merged".to_string()),
                    minor: Err("no value supplied for minor".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    reads: Err("no value supplied for reads".to_string()),
                    sectors_discarded: Ok(Default::default()),
                    sectors_read: Err("no value supplied for sectors_read".to_string()),
                    sectors_written: Err("no value supplied for sectors_written".to_string()),
                    time_discarding_ms: Ok(Default::default()),
                    time_flushing_ms: Ok(Default::default()),
                    time_in_progress_ms: Err(
                        "no value supplied for time_in_progress_ms".to_string()
                    ),
                    time_reading_ms: Err("no value supplied for time_reading_ms".to_string()),
                    time_writing_ms: Err("no value supplied for time_writing_ms".to_string()),
                    weighted_time_in_progress_ms: Err(
                        "no value supplied for weighted_time_in_progress_ms".to_string(),
                    ),
                    writes: Err("no value supplied for writes".to_string()),
                    writes_merged: Err("no value supplied for writes_merged".to_string()),
                }
            }
        }

        impl MconnSnapshotDisk {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn discards<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.discards = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for discards: {e}"));
                self
            }
            pub fn discards_merged<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.discards_merged = value.try_into().map_err(|e| {
                    format!("error converting supplied value for discards_merged: {e}")
                });
                self
            }
            pub fn flushes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.flushes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for flushes: {e}"));
                self
            }
            pub fn in_progress<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.in_progress = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for in_progress: {e}"));
                self
            }
            pub fn major<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.major = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for major: {e}"));
                self
            }
            pub fn merged<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.merged = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for merged: {e}"));
                self
            }
            pub fn minor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.minor = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for minor: {e}"));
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
            pub fn reads<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.reads = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for reads: {e}"));
                self
            }
            pub fn sectors_discarded<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.sectors_discarded = value.try_into().map_err(|e| {
                    format!("error converting supplied value for sectors_discarded: {e}")
                });
                self
            }
            pub fn sectors_read<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sectors_read = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sectors_read: {e}"));
                self
            }
            pub fn sectors_written<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sectors_written = value.try_into().map_err(|e| {
                    format!("error converting supplied value for sectors_written: {e}")
                });
                self
            }
            pub fn time_discarding_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.time_discarding_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for time_discarding_ms: {e}")
                });
                self
            }
            pub fn time_flushing_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.time_flushing_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for time_flushing_ms: {e}")
                });
                self
            }
            pub fn time_in_progress_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.time_in_progress_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for time_in_progress_ms: {e}")
                });
                self
            }
            pub fn time_reading_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.time_reading_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for time_reading_ms: {e}")
                });
                self
            }
            pub fn time_writing_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.time_writing_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for time_writing_ms: {e}")
                });
                self
            }
            pub fn weighted_time_in_progress_ms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.weighted_time_in_progress_ms = value.try_into().map_err(|e| {
                    format!("error converting supplied value for weighted_time_in_progress_ms: {e}")
                });
                self
            }
            pub fn writes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.writes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for writes: {e}"));
                self
            }
            pub fn writes_merged<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.writes_merged = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for writes_merged: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotDisk> for super::MconnSnapshotDisk {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotDisk,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    discards: value.discards?,
                    discards_merged: value.discards_merged?,
                    flushes: value.flushes?,
                    in_progress: value.in_progress?,
                    major: value.major?,
                    merged: value.merged?,
                    minor: value.minor?,
                    name: value.name?,
                    reads: value.reads?,
                    sectors_discarded: value.sectors_discarded?,
                    sectors_read: value.sectors_read?,
                    sectors_written: value.sectors_written?,
                    time_discarding_ms: value.time_discarding_ms?,
                    time_flushing_ms: value.time_flushing_ms?,
                    time_in_progress_ms: value.time_in_progress_ms?,
                    time_reading_ms: value.time_reading_ms?,
                    time_writing_ms: value.time_writing_ms?,
                    weighted_time_in_progress_ms: value.weighted_time_in_progress_ms?,
                    writes: value.writes?,
                    writes_merged: value.writes_merged?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotDisk> for MconnSnapshotDisk {
            fn from(value: super::MconnSnapshotDisk) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    discards: Ok(value.discards),
                    discards_merged: Ok(value.discards_merged),
                    flushes: Ok(value.flushes),
                    in_progress: Ok(value.in_progress),
                    major: Ok(value.major),
                    merged: Ok(value.merged),
                    minor: Ok(value.minor),
                    name: Ok(value.name),
                    reads: Ok(value.reads),
                    sectors_discarded: Ok(value.sectors_discarded),
                    sectors_read: Ok(value.sectors_read),
                    sectors_written: Ok(value.sectors_written),
                    time_discarding_ms: Ok(value.time_discarding_ms),
                    time_flushing_ms: Ok(value.time_flushing_ms),
                    time_in_progress_ms: Ok(value.time_in_progress_ms),
                    time_reading_ms: Ok(value.time_reading_ms),
                    time_writing_ms: Ok(value.time_writing_ms),
                    weighted_time_in_progress_ms: Ok(value.weighted_time_in_progress_ms),
                    writes: Ok(value.writes),
                    writes_merged: Ok(value.writes_merged),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotInterface {
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ip_addresses: ::std::result::Result<
                ::std::vec::Vec<super::MconnSnapshotInterfaceAddress>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            operstate: ::std::result::Result<::std::string::String, ::std::string::String>,
            speed: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotInterface {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    ip_addresses: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    operstate: Err("no value supplied for operstate".to_string()),
                    speed: Ok(Default::default()),
                }
            }
        }

        impl MconnSnapshotInterface {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn ip_addresses<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MconnSnapshotInterfaceAddress>>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_addresses = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip_addresses: {e}"));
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
            pub fn operstate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.operstate = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for operstate: {e}"));
                self
            }
            pub fn speed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.speed = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for speed: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotInterface> for super::MconnSnapshotInterface {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotInterface,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    ip_addresses: value.ip_addresses?,
                    name: value.name?,
                    operstate: value.operstate?,
                    speed: value.speed?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotInterface> for MconnSnapshotInterface {
            fn from(value: super::MconnSnapshotInterface) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    ip_addresses: Ok(value.ip_addresses),
                    name: Ok(value.name),
                    operstate: Ok(value.operstate),
                    speed: Ok(value.speed),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotInterfaceAddress {
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            interface_name: ::std::result::Result<::std::string::String, ::std::string::String>,
            ip_address: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotInterfaceAddress {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    interface_name: Err("no value supplied for interface_name".to_string()),
                    ip_address: Err("no value supplied for ip_address".to_string()),
                }
            }
        }

        impl MconnSnapshotInterfaceAddress {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn interface_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.interface_name = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interface_name: {e}")
                });
                self
            }
            pub fn ip_address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_address = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip_address: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotInterfaceAddress>
            for super::MconnSnapshotInterfaceAddress
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotInterfaceAddress,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    interface_name: value.interface_name?,
                    ip_address: value.ip_address?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotInterfaceAddress> for MconnSnapshotInterfaceAddress {
            fn from(value: super::MconnSnapshotInterfaceAddress) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    interface_name: Ok(value.interface_name),
                    ip_address: Ok(value.ip_address),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotMetadata {
            a: ::std::result::Result<f64, ::std::string::String>,
            t: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotMetadata {
            fn default() -> Self {
                Self {
                    a: Err("no value supplied for a".to_string()),
                    t: Err("no value supplied for t".to_string()),
                }
            }
        }

        impl MconnSnapshotMetadata {
            pub fn a<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.a = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for a: {e}"));
                self
            }
            pub fn t<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.t = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for t: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotMetadata> for super::MconnSnapshotMetadata {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotMetadata,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    a: value.a?,
                    t: value.t?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotMetadata> for MconnSnapshotMetadata {
            fn from(value: super::MconnSnapshotMetadata) -> Self {
                Self {
                    a: Ok(value.a),
                    t: Ok(value.t),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotMount {
            available_bytes:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            file_system: ::std::result::Result<::std::string::String, ::std::string::String>,
            is_read_only: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            is_removable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            kind: ::std::result::Result<::std::string::String, ::std::string::String>,
            mount_point: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            total_bytes: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotMount {
            fn default() -> Self {
                Self {
                    available_bytes: Ok(Default::default()),
                    connector_id: Ok(Default::default()),
                    file_system: Err("no value supplied for file_system".to_string()),
                    is_read_only: Ok(Default::default()),
                    is_removable: Ok(Default::default()),
                    kind: Err("no value supplied for kind".to_string()),
                    mount_point: Err("no value supplied for mount_point".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    total_bytes: Ok(Default::default()),
                }
            }
        }

        impl MconnSnapshotMount {
            pub fn available_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.available_bytes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for available_bytes: {e}")
                });
                self
            }
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn file_system<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.file_system = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for file_system: {e}"));
                self
            }
            pub fn is_read_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_read_only = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for is_read_only: {e}"));
                self
            }
            pub fn is_removable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_removable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for is_removable: {e}"));
                self
            }
            pub fn kind<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.kind = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kind: {e}"));
                self
            }
            pub fn mount_point<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.mount_point = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mount_point: {e}"));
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
            pub fn total_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_bytes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_bytes: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotMount> for super::MconnSnapshotMount {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotMount,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    available_bytes: value.available_bytes?,
                    connector_id: value.connector_id?,
                    file_system: value.file_system?,
                    is_read_only: value.is_read_only?,
                    is_removable: value.is_removable?,
                    kind: value.kind?,
                    mount_point: value.mount_point?,
                    name: value.name?,
                    total_bytes: value.total_bytes?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotMount> for MconnSnapshotMount {
            fn from(value: super::MconnSnapshotMount) -> Self {
                Self {
                    available_bytes: Ok(value.available_bytes),
                    connector_id: Ok(value.connector_id),
                    file_system: Ok(value.file_system),
                    is_read_only: Ok(value.is_read_only),
                    is_removable: Ok(value.is_removable),
                    kind: Ok(value.kind),
                    mount_point: Ok(value.mount_point),
                    name: Ok(value.name),
                    total_bytes: Ok(value.total_bytes),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotNetdev {
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            recv_bytes: ::std::result::Result<f64, ::std::string::String>,
            recv_compressed: ::std::result::Result<f64, ::std::string::String>,
            recv_drop: ::std::result::Result<f64, ::std::string::String>,
            recv_errs: ::std::result::Result<f64, ::std::string::String>,
            recv_fifo: ::std::result::Result<f64, ::std::string::String>,
            recv_frame: ::std::result::Result<f64, ::std::string::String>,
            recv_multicast: ::std::result::Result<f64, ::std::string::String>,
            recv_packets: ::std::result::Result<f64, ::std::string::String>,
            sent_bytes: ::std::result::Result<f64, ::std::string::String>,
            sent_carrier: ::std::result::Result<f64, ::std::string::String>,
            sent_colls: ::std::result::Result<f64, ::std::string::String>,
            sent_compressed: ::std::result::Result<f64, ::std::string::String>,
            sent_drop: ::std::result::Result<f64, ::std::string::String>,
            sent_errs: ::std::result::Result<f64, ::std::string::String>,
            sent_fifo: ::std::result::Result<f64, ::std::string::String>,
            sent_packets: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotNetdev {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    recv_bytes: Err("no value supplied for recv_bytes".to_string()),
                    recv_compressed: Err("no value supplied for recv_compressed".to_string()),
                    recv_drop: Err("no value supplied for recv_drop".to_string()),
                    recv_errs: Err("no value supplied for recv_errs".to_string()),
                    recv_fifo: Err("no value supplied for recv_fifo".to_string()),
                    recv_frame: Err("no value supplied for recv_frame".to_string()),
                    recv_multicast: Err("no value supplied for recv_multicast".to_string()),
                    recv_packets: Err("no value supplied for recv_packets".to_string()),
                    sent_bytes: Err("no value supplied for sent_bytes".to_string()),
                    sent_carrier: Err("no value supplied for sent_carrier".to_string()),
                    sent_colls: Err("no value supplied for sent_colls".to_string()),
                    sent_compressed: Err("no value supplied for sent_compressed".to_string()),
                    sent_drop: Err("no value supplied for sent_drop".to_string()),
                    sent_errs: Err("no value supplied for sent_errs".to_string()),
                    sent_fifo: Err("no value supplied for sent_fifo".to_string()),
                    sent_packets: Err("no value supplied for sent_packets".to_string()),
                }
            }
        }

        impl MconnSnapshotNetdev {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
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
            pub fn recv_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_bytes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for recv_bytes: {e}"));
                self
            }
            pub fn recv_compressed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_compressed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for recv_compressed: {e}")
                });
                self
            }
            pub fn recv_drop<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_drop = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for recv_drop: {e}"));
                self
            }
            pub fn recv_errs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_errs = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for recv_errs: {e}"));
                self
            }
            pub fn recv_fifo<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_fifo = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for recv_fifo: {e}"));
                self
            }
            pub fn recv_frame<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_frame = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for recv_frame: {e}"));
                self
            }
            pub fn recv_multicast<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_multicast = value.try_into().map_err(|e| {
                    format!("error converting supplied value for recv_multicast: {e}")
                });
                self
            }
            pub fn recv_packets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.recv_packets = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for recv_packets: {e}"));
                self
            }
            pub fn sent_bytes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_bytes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sent_bytes: {e}"));
                self
            }
            pub fn sent_carrier<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_carrier = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sent_carrier: {e}"));
                self
            }
            pub fn sent_colls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_colls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sent_colls: {e}"));
                self
            }
            pub fn sent_compressed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_compressed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for sent_compressed: {e}")
                });
                self
            }
            pub fn sent_drop<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_drop = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sent_drop: {e}"));
                self
            }
            pub fn sent_errs<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_errs = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sent_errs: {e}"));
                self
            }
            pub fn sent_fifo<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_fifo = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sent_fifo: {e}"));
                self
            }
            pub fn sent_packets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.sent_packets = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sent_packets: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotNetdev> for super::MconnSnapshotNetdev {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotNetdev,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    name: value.name?,
                    recv_bytes: value.recv_bytes?,
                    recv_compressed: value.recv_compressed?,
                    recv_drop: value.recv_drop?,
                    recv_errs: value.recv_errs?,
                    recv_fifo: value.recv_fifo?,
                    recv_frame: value.recv_frame?,
                    recv_multicast: value.recv_multicast?,
                    recv_packets: value.recv_packets?,
                    sent_bytes: value.sent_bytes?,
                    sent_carrier: value.sent_carrier?,
                    sent_colls: value.sent_colls?,
                    sent_compressed: value.sent_compressed?,
                    sent_drop: value.sent_drop?,
                    sent_errs: value.sent_errs?,
                    sent_fifo: value.sent_fifo?,
                    sent_packets: value.sent_packets?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotNetdev> for MconnSnapshotNetdev {
            fn from(value: super::MconnSnapshotNetdev) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    name: Ok(value.name),
                    recv_bytes: Ok(value.recv_bytes),
                    recv_compressed: Ok(value.recv_compressed),
                    recv_drop: Ok(value.recv_drop),
                    recv_errs: Ok(value.recv_errs),
                    recv_fifo: Ok(value.recv_fifo),
                    recv_frame: Ok(value.recv_frame),
                    recv_multicast: Ok(value.recv_multicast),
                    recv_packets: Ok(value.recv_packets),
                    sent_bytes: Ok(value.sent_bytes),
                    sent_carrier: Ok(value.sent_carrier),
                    sent_colls: Ok(value.sent_colls),
                    sent_compressed: Ok(value.sent_compressed),
                    sent_drop: Ok(value.sent_drop),
                    sent_errs: Ok(value.sent_errs),
                    sent_fifo: Ok(value.sent_fifo),
                    sent_packets: Ok(value.sent_packets),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotThermal {
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            critical_celcius:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            current_celcius:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            label: ::std::result::Result<::std::string::String, ::std::string::String>,
            max_celcius: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotThermal {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    critical_celcius: Ok(Default::default()),
                    current_celcius: Ok(Default::default()),
                    label: Err("no value supplied for label".to_string()),
                    max_celcius: Ok(Default::default()),
                }
            }
        }

        impl MconnSnapshotThermal {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn critical_celcius<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.critical_celcius = value.try_into().map_err(|e| {
                    format!("error converting supplied value for critical_celcius: {e}")
                });
                self
            }
            pub fn current_celcius<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.current_celcius = value.try_into().map_err(|e| {
                    format!("error converting supplied value for current_celcius: {e}")
                });
                self
            }
            pub fn label<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.label = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for label: {e}"));
                self
            }
            pub fn max_celcius<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.max_celcius = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for max_celcius: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotThermal> for super::MconnSnapshotThermal {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotThermal,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    critical_celcius: value.critical_celcius?,
                    current_celcius: value.current_celcius?,
                    label: value.label?,
                    max_celcius: value.max_celcius?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotThermal> for MconnSnapshotThermal {
            fn from(value: super::MconnSnapshotThermal) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    critical_celcius: Ok(value.critical_celcius),
                    current_celcius: Ok(value.current_celcius),
                    label: Ok(value.label),
                    max_celcius: Ok(value.max_celcius),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MconnSnapshotTunnel {
            connector_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            health_state: ::std::result::Result<::std::string::String, ::std::string::String>,
            health_value: ::std::result::Result<f64, ::std::string::String>,
            interface_name: ::std::result::Result<::std::string::String, ::std::string::String>,
            probed_mtu: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            recent_healthy_pings:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            recent_unhealthy_pings:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            tunnel_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for MconnSnapshotTunnel {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    health_state: Err("no value supplied for health_state".to_string()),
                    health_value: Err("no value supplied for health_value".to_string()),
                    interface_name: Err("no value supplied for interface_name".to_string()),
                    probed_mtu: Ok(Default::default()),
                    recent_healthy_pings: Ok(Default::default()),
                    recent_unhealthy_pings: Ok(Default::default()),
                    tunnel_id: Err("no value supplied for tunnel_id".to_string()),
                }
            }
        }

        impl MconnSnapshotTunnel {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn health_state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.health_state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for health_state: {e}"));
                self
            }
            pub fn health_value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.health_value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for health_value: {e}"));
                self
            }
            pub fn interface_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.interface_name = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interface_name: {e}")
                });
                self
            }
            pub fn probed_mtu<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.probed_mtu = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for probed_mtu: {e}"));
                self
            }
            pub fn recent_healthy_pings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.recent_healthy_pings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for recent_healthy_pings: {e}")
                });
                self
            }
            pub fn recent_unhealthy_pings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.recent_unhealthy_pings = value.try_into().map_err(|e| {
                    format!("error converting supplied value for recent_unhealthy_pings: {e}")
                });
                self
            }
            pub fn tunnel_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.tunnel_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tunnel_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnSnapshotTunnel> for super::MconnSnapshotTunnel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnSnapshotTunnel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    health_state: value.health_state?,
                    health_value: value.health_value?,
                    interface_name: value.interface_name?,
                    probed_mtu: value.probed_mtu?,
                    recent_healthy_pings: value.recent_healthy_pings?,
                    recent_unhealthy_pings: value.recent_unhealthy_pings?,
                    tunnel_id: value.tunnel_id?,
                })
            }
        }

        impl ::std::convert::From<super::MconnSnapshotTunnel> for MconnSnapshotTunnel {
            fn from(value: super::MconnSnapshotTunnel) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    health_state: Ok(value.health_state),
                    health_value: Ok(value.health_value),
                    interface_name: Ok(value.interface_name),
                    probed_mtu: Ok(value.probed_mtu),
                    recent_healthy_pings: Ok(value.recent_healthy_pings),
                    recent_unhealthy_pings: Ok(value.recent_unhealthy_pings),
                    tunnel_id: Ok(value.tunnel_id),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct MconnUuid(pub ::std::string::String);

    impl ::std::ops::Deref for MconnUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<MconnUuid> for ::std::string::String {
        fn from(value: MconnUuid) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for MconnUuid {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for MconnUuid {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for MconnUuid {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
