use crate::secondary::types::*;

    #[serde(transparent)]
    pub struct SecondaryDnsAccountIdentifier(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsAccountIdentifier> for ::std::string::String {
        fn from(value: SecondaryDnsAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsAccountIdentifier {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsAccountIdentifier {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsAccountIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsAcl {
            id: ::std::result::Result<
                super::SecondaryDnsComponentsSchemasIdentifier,
                ::std::string::String,
            >,
            ip_range: ::std::result::Result<super::SecondaryDnsIpRange, ::std::string::String>,
            name: ::std::result::Result<
                super::SecondaryDnsAclComponentsSchemasName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsAcl {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    ip_range: Err("no value supplied for ip_range".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl SecondaryDnsAcl {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsComponentsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn ip_range<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsIpRange>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_range = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip_range: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsAclComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsAcl> for super::SecondaryDnsAcl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsAcl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    ip_range: value.ip_range?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsAcl> for SecondaryDnsAcl {
            fn from(value: super::SecondaryDnsAcl) -> Self {
                Self {
                    id: Ok(value.id),
                    ip_range: Ok(value.ip_range),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsAclComponentsSchemasName(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsAclComponentsSchemasName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsAclComponentsSchemasName> for ::std::string::String {
        fn from(value: SecondaryDnsAclComponentsSchemasName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsAclComponentsSchemasName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsAclComponentsSchemasName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsAclComponentsSchemasName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsAclCreateAclBody {
            ip_range: ::std::result::Result<super::SecondaryDnsIpRange, ::std::string::String>,
            name: ::std::result::Result<
                super::SecondaryDnsAclComponentsSchemasName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsAclCreateAclBody {
            fn default() -> Self {
                Self {
                    ip_range: Err("no value supplied for ip_range".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl SecondaryDnsAclCreateAclBody {
            pub fn ip_range<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsIpRange>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_range = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip_range: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsAclComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsAclCreateAclBody> for super::SecondaryDnsAclCreateAclBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsAclCreateAclBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ip_range: value.ip_range?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsAclCreateAclBody> for SecondaryDnsAclCreateAclBody {
            fn from(value: super::SecondaryDnsAclCreateAclBody) -> Self {
                Self {
                    ip_range: Ok(value.ip_range),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsAlgo(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsAlgo {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsAlgo> for ::std::string::String {
        fn from(value: SecondaryDnsAlgo) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsAlgo {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsAlgo {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsAlgo {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsApiResponseCollection {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsApiResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsApiResponseCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SecondaryDnsApiResponseCollection>
            for super::SecondaryDnsApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsApiResponseCollection>
            for SecondaryDnsApiResponseCollection
        {
            fn from(value: super::SecondaryDnsApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsApiResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsApiResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsApiResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SecondaryDnsApiResponseCollectionResultInfo>
            for super::SecondaryDnsApiResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsApiResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsApiResponseCollectionResultInfo>
            for SecondaryDnsApiResponseCollectionResultInfo
        {
            fn from(value: super::SecondaryDnsApiResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsApiResponseCommon {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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

        impl ::std::convert::TryFrom<SecondaryDnsApiResponseCommon>
            for super::SecondaryDnsApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsApiResponseCommon> for SecondaryDnsApiResponseCommon {
            fn from(value: super::SecondaryDnsApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::SecondaryDnsApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::SecondaryDnsApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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

        impl ::std::convert::TryFrom<SecondaryDnsApiResponseCommonFailure>
            for super::SecondaryDnsApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsApiResponseCommonFailure>
            for SecondaryDnsApiResponseCommonFailure
        {
            fn from(value: super::SecondaryDnsApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsApiResponseCommonFailureErrorsItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsApiResponseCommonFailureErrorsItem {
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
                    ::std::option::Option<
                        super::SecondaryDnsApiResponseCommonFailureErrorsItemSource,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsApiResponseCommonFailureErrorsItem>
            for super::SecondaryDnsApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsApiResponseCommonFailureErrorsItem>
            for SecondaryDnsApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::SecondaryDnsApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsApiResponseCommonFailureErrorsItemSource {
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

        impl ::std::convert::TryFrom<SecondaryDnsApiResponseCommonFailureErrorsItemSource>
            for super::SecondaryDnsApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsApiResponseCommonFailureErrorsItemSource>
            for SecondaryDnsApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::SecondaryDnsApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///`SecondaryDnsApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/secondary-dns_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsApiResponseSingle(pub SecondaryDnsApiResponseCommon);

    impl ::std::ops::Deref for SecondaryDnsApiResponseSingle {
        type Target = SecondaryDnsApiResponseCommon;
        fn deref(&self) -> &SecondaryDnsApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsApiResponseSingle> for SecondaryDnsApiResponseCommon {
        fn from(value: SecondaryDnsApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SecondaryDnsApiResponseCommon> for SecondaryDnsApiResponseSingle {
        fn from(value: SecondaryDnsApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`SecondaryDnsAutoRefreshSeconds`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How often should a secondary zone auto refresh
    /// regardless of DNS NOTIFY.\nNot applicable for primary zones.",
    ///  "examples": [
    ///    86400
    ///  ],
    ///  "type": "number",
    ///  "minimum": 300.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsAutoRefreshSeconds(pub f64);

    impl ::std::ops::Deref for SecondaryDnsAutoRefreshSeconds {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsAutoRefreshSeconds> for f64 {
        fn from(value: SecondaryDnsAutoRefreshSeconds) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for SecondaryDnsAutoRefreshSeconds {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsAutoRefreshSeconds {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecondaryDnsAutoRefreshSeconds {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecondaryDnsAutoRefreshSeconds {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecondaryDnsAutoRefreshSeconds {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsComponentsSchemasIdResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsComponentsSchemasIdResponseResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsComponentsSchemasIdResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsComponentsSchemasIdResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsComponentsSchemasIdResponseResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsComponentsSchemasIdResponse>
            for super::SecondaryDnsComponentsSchemasIdResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsComponentsSchemasIdResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsComponentsSchemasIdResponse>
            for SecondaryDnsComponentsSchemasIdResponse
        {
            fn from(value: super::SecondaryDnsComponentsSchemasIdResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsComponentsSchemasIdResponseResult {
            id: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsComponentsSchemasIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsComponentsSchemasIdResponseResult {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsComponentsSchemasIdResponseResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SecondaryDnsComponentsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsComponentsSchemasIdResponseResult>
            for super::SecondaryDnsComponentsSchemasIdResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsComponentsSchemasIdResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsComponentsSchemasIdResponseResult>
            for SecondaryDnsComponentsSchemasIdResponseResult
        {
            fn from(value: super::SecondaryDnsComponentsSchemasIdResponseResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsComponentsSchemasIdentifier(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsComponentsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsComponentsSchemasIdentifier> for ::std::string::String {
        fn from(value: SecondaryDnsComponentsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsComponentsSchemasIdentifier {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsComponentsSchemasIdentifier {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsComponentsSchemasIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsComponentsSchemasResponseCollection {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::SecondaryDnsAcl>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<
                    super::SecondaryDnsComponentsSchemasResponseCollectionResultInfo,
                >,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsComponentsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsComponentsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SecondaryDnsAcl>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SecondaryDnsComponentsSchemasResponseCollectionResultInfo,
                    >,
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

        impl ::std::convert::TryFrom<SecondaryDnsComponentsSchemasResponseCollection>
            for super::SecondaryDnsComponentsSchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsComponentsSchemasResponseCollection,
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

        impl ::std::convert::From<super::SecondaryDnsComponentsSchemasResponseCollection>
            for SecondaryDnsComponentsSchemasResponseCollection
        {
            fn from(value: super::SecondaryDnsComponentsSchemasResponseCollection) -> Self {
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
        pub struct SecondaryDnsComponentsSchemasResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsComponentsSchemasResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsComponentsSchemasResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SecondaryDnsComponentsSchemasResponseCollectionResultInfo>
            for super::SecondaryDnsComponentsSchemasResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsComponentsSchemasResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsComponentsSchemasResponseCollectionResultInfo>
            for SecondaryDnsComponentsSchemasResponseCollectionResultInfo
        {
            fn from(
                value: super::SecondaryDnsComponentsSchemasResponseCollectionResultInfo,
            ) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsComponentsSchemasSingleResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsAcl>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsComponentsSchemasSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsComponentsSchemasSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsAcl>>,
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

        impl ::std::convert::TryFrom<SecondaryDnsComponentsSchemasSingleResponse>
            for super::SecondaryDnsComponentsSchemasSingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsComponentsSchemasSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsComponentsSchemasSingleResponse>
            for SecondaryDnsComponentsSchemasSingleResponse
        {
            fn from(value: super::SecondaryDnsComponentsSchemasSingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsDisableTransferResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsDisableTransferResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsDisableTransferResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsDisableTransferResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsDisableTransferResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsDisableTransferResponse>
            for super::SecondaryDnsDisableTransferResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsDisableTransferResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsDisableTransferResponse>
            for SecondaryDnsDisableTransferResponse
        {
            fn from(value: super::SecondaryDnsDisableTransferResponse) -> Self {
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
    pub struct SecondaryDnsDisableTransferResult(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsDisableTransferResult {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsDisableTransferResult> for ::std::string::String {
        fn from(value: SecondaryDnsDisableTransferResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsDisableTransferResult {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsDisableTransferResult {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsDisableTransferResult {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsDnsSecondarySecondaryZone {
            auto_refresh_seconds:
                ::std::result::Result<super::SecondaryDnsAutoRefreshSeconds, ::std::string::String>,
            id: ::std::result::Result<super::SecondaryDnsIdentifier, ::std::string::String>,
            name: ::std::result::Result<super::SecondaryDnsName, ::std::string::String>,
            peers: ::std::result::Result<super::SecondaryDnsPeers, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsDnsSecondarySecondaryZone {
            fn default() -> Self {
                Self {
                    auto_refresh_seconds: Err(
                        "no value supplied for auto_refresh_seconds".to_string()
                    ),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    peers: Err("no value supplied for peers".to_string()),
                }
            }
        }

        impl SecondaryDnsDnsSecondarySecondaryZone {
            pub fn auto_refresh_seconds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsAutoRefreshSeconds>,
                T::Error: ::std::fmt::Display,
            {
                self.auto_refresh_seconds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auto_refresh_seconds: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn peers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsPeers>,
                T::Error: ::std::fmt::Display,
            {
                self.peers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for peers: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsDnsSecondarySecondaryZone>
            for super::SecondaryDnsDnsSecondarySecondaryZone
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsDnsSecondarySecondaryZone,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    auto_refresh_seconds: value.auto_refresh_seconds?,
                    id: value.id?,
                    name: value.name?,
                    peers: value.peers?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsDnsSecondarySecondaryZone>
            for SecondaryDnsDnsSecondarySecondaryZone
        {
            fn from(value: super::SecondaryDnsDnsSecondarySecondaryZone) -> Self {
                Self {
                    auto_refresh_seconds: Ok(value.auto_refresh_seconds),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    peers: Ok(value.peers),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsEnableTransferResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsEnableTransferResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsEnableTransferResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsEnableTransferResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsEnableTransferResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsEnableTransferResponse>
            for super::SecondaryDnsEnableTransferResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsEnableTransferResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsEnableTransferResponse>
            for SecondaryDnsEnableTransferResponse
        {
            fn from(value: super::SecondaryDnsEnableTransferResponse) -> Self {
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
    pub struct SecondaryDnsEnableTransferResult(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsEnableTransferResult {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsEnableTransferResult> for ::std::string::String {
        fn from(value: SecondaryDnsEnableTransferResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsEnableTransferResult {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsEnableTransferResult {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsEnableTransferResult {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsForceResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsForceResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsForceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsForceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsForceResult>>,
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

        impl ::std::convert::TryFrom<SecondaryDnsForceResponse> for super::SecondaryDnsForceResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsForceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsForceResponse> for SecondaryDnsForceResponse {
            fn from(value: super::SecondaryDnsForceResponse) -> Self {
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
    pub struct SecondaryDnsForceResult(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsForceResult {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsForceResult> for ::std::string::String {
        fn from(value: SecondaryDnsForceResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsForceResult {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsForceResult {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsForceResult {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsIdResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsIdResponseResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsIdResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsIdResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsIdResponseResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsIdResponse> for super::SecondaryDnsIdResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsIdResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsIdResponse> for SecondaryDnsIdResponse {
            fn from(value: super::SecondaryDnsIdResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsIdResponseResult {
            id: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsIdResponseResult {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsIdResponseResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsIdResponseResult> for super::SecondaryDnsIdResponseResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsIdResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsIdResponseResult> for SecondaryDnsIdResponseResult {
            fn from(value: super::SecondaryDnsIdResponseResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsIdentifier(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsIdentifier> for ::std::string::String {
        fn from(value: SecondaryDnsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsIdentifier {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsIdentifier {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Enable IXFR transfer protocol, default is AXFR. Only applicable to
    /// secondary zones.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Enable IXFR transfer protocol, default is AXFR. Only
    /// applicable to secondary zones.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsIxfrEnable(pub bool);

    impl ::std::ops::Deref for SecondaryDnsIxfrEnable {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsIxfrEnable> for bool {
        fn from(value: SecondaryDnsIxfrEnable) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for SecondaryDnsIxfrEnable {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsIxfrEnable {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecondaryDnsIxfrEnable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecondaryDnsIxfrEnable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecondaryDnsIxfrEnable {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`SecondaryDnsMessages`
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
    pub struct SecondaryDnsMessages(pub ::std::vec::Vec<SecondaryDnsMessagesItem>);

    impl ::std::ops::Deref for SecondaryDnsMessages {
        type Target = ::std::vec::Vec<SecondaryDnsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<SecondaryDnsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsMessages> for ::std::vec::Vec<SecondaryDnsMessagesItem> {
        fn from(value: SecondaryDnsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SecondaryDnsMessagesItem>> for SecondaryDnsMessages {
        fn from(value: ::std::vec::Vec<SecondaryDnsMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsMessagesItem {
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
                    ::std::option::Option<super::SecondaryDnsMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsMessagesItem> for super::SecondaryDnsMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsMessagesItem> for SecondaryDnsMessagesItem {
            fn from(value: super::SecondaryDnsMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsMessagesItemSource {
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

        impl ::std::convert::TryFrom<SecondaryDnsMessagesItemSource>
            for super::SecondaryDnsMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsMessagesItemSource>
            for SecondaryDnsMessagesItemSource
        {
            fn from(value: super::SecondaryDnsMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsName(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsName> for ::std::string::String {
        fn from(value: SecondaryDnsName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsPeer {
            id: ::std::result::Result<
                super::SecondaryDnsComponentsSchemasIdentifier,
                ::std::string::String,
            >,
            ip: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsIp>,
                ::std::string::String,
            >,
            ixfr_enable: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsIxfrEnable>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                super::SecondaryDnsComponentsSchemasName,
                ::std::string::String,
            >,
            port: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsPort>,
                ::std::string::String,
            >,
            tsig_id: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTsigId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsPeer {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    ip: Ok(Default::default()),
                    ixfr_enable: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    port: Ok(Default::default()),
                    tsig_id: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsPeer {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsComponentsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn ip<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsIp>>,
                T::Error: ::std::fmt::Display,
            {
                self.ip = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip: {e}"));
                self
            }
            pub fn ixfr_enable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsIxfrEnable>>,
                T::Error: ::std::fmt::Display,
            {
                self.ixfr_enable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ixfr_enable: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn port<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsPort>>,
                T::Error: ::std::fmt::Display,
            {
                self.port = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for port: {e}"));
                self
            }
            pub fn tsig_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTsigId>>,
                T::Error: ::std::fmt::Display,
            {
                self.tsig_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tsig_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsPeer> for super::SecondaryDnsPeer {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsPeer,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    ip: value.ip?,
                    ixfr_enable: value.ixfr_enable?,
                    name: value.name?,
                    port: value.port?,
                    tsig_id: value.tsig_id?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsPeer> for SecondaryDnsPeer {
            fn from(value: super::SecondaryDnsPeer) -> Self {
                Self {
                    id: Ok(value.id),
                    ip: Ok(value.ip),
                    ixfr_enable: Ok(value.ixfr_enable),
                    name: Ok(value.name),
                    port: Ok(value.port),
                    tsig_id: Ok(value.tsig_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsPeerCreatePeerBody {
            name: ::std::result::Result<
                super::SecondaryDnsComponentsSchemasName,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsPeerCreatePeerBody {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl SecondaryDnsPeerCreatePeerBody {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsPeerCreatePeerBody>
            for super::SecondaryDnsPeerCreatePeerBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsPeerCreatePeerBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { name: value.name? })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsPeerCreatePeerBody>
            for SecondaryDnsPeerCreatePeerBody
        {
            fn from(value: super::SecondaryDnsPeerCreatePeerBody) -> Self {
                Self {
                    name: Ok(value.name),
                }
            }
        }

    ///A list of peer tags.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A list of peer tags.",
    ///  "examples": [
    ///    [
    ///      "23ff594956f20c2a721606e94745a8aa",
    ///      "00920f38ce07c2e2f4df50b1f61d4194"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/secondary-dns_identifier"
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsPeers(pub ::std::vec::Vec<SecondaryDnsIdentifier>);

    impl ::std::ops::Deref for SecondaryDnsPeers {
        type Target = ::std::vec::Vec<SecondaryDnsIdentifier>;
        fn deref(&self) -> &::std::vec::Vec<SecondaryDnsIdentifier> {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsPeers> for ::std::vec::Vec<SecondaryDnsIdentifier> {
        fn from(value: SecondaryDnsPeers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SecondaryDnsIdentifier>> for SecondaryDnsPeers {
        fn from(value: ::std::vec::Vec<SecondaryDnsIdentifier>) -> Self {
            Self(value)
        }
    }

    ///`SecondaryDnsPort`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "DNS port of primary or secondary nameserver, depending
    /// on what zone this peer is linked to.",
    ///  "examples": [
    ///    53
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsPort(pub f64);

    impl ::std::ops::Deref for SecondaryDnsPort {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsPort> for f64 {
        fn from(value: SecondaryDnsPort) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for SecondaryDnsPort {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsPort {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecondaryDnsPort {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecondaryDnsPort {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecondaryDnsPort {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsResponseCollection {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::SecondaryDnsTsig>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SecondaryDnsTsig>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SecondaryDnsResponseCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SecondaryDnsResponseCollection>
            for super::SecondaryDnsResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsResponseCollection,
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

        impl ::std::convert::From<super::SecondaryDnsResponseCollection>
            for SecondaryDnsResponseCollection
        {
            fn from(value: super::SecondaryDnsResponseCollection) -> Self {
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
        pub struct SecondaryDnsResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SecondaryDnsResponseCollectionResultInfo>
            for super::SecondaryDnsResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsResponseCollectionResultInfo>
            for SecondaryDnsResponseCollectionResultInfo
        {
            fn from(value: super::SecondaryDnsResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSchemasForceResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSchemasForceResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSchemasForceResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsSchemasForceResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsSchemasForceResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsSchemasForceResponse>
            for super::SecondaryDnsSchemasForceResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSchemasForceResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSchemasForceResponse>
            for SecondaryDnsSchemasForceResponse
        {
            fn from(value: super::SecondaryDnsSchemasForceResponse) -> Self {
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
    pub struct SecondaryDnsSchemasForceResult(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsSchemasForceResult {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsSchemasForceResult> for ::std::string::String {
        fn from(value: SecondaryDnsSchemasForceResult) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsSchemasForceResult {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsSchemasForceResult {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsSchemasForceResult {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSchemasIdResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSchemasIdResponseResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSchemasIdResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsSchemasIdResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsSchemasIdResponseResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsSchemasIdResponse>
            for super::SecondaryDnsSchemasIdResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSchemasIdResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSchemasIdResponse> for SecondaryDnsSchemasIdResponse {
            fn from(value: super::SecondaryDnsSchemasIdResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSchemasIdResponseResult {
            id: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSchemasIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsSchemasIdResponseResult {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsSchemasIdResponseResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SecondaryDnsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsSchemasIdResponseResult>
            for super::SecondaryDnsSchemasIdResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSchemasIdResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSchemasIdResponseResult>
            for SecondaryDnsSchemasIdResponseResult
        {
            fn from(value: super::SecondaryDnsSchemasIdResponseResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsSchemasIdentifier(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsSchemasIdentifier> for ::std::string::String {
        fn from(value: SecondaryDnsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsSchemasIdentifier {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsSchemasIdentifier {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsSchemasIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSchemasResponseCollection {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::SecondaryDnsPeer>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSchemasResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSchemasResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsSchemasResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SecondaryDnsPeer>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SecondaryDnsSchemasResponseCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SecondaryDnsSchemasResponseCollection>
            for super::SecondaryDnsSchemasResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSchemasResponseCollection,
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

        impl ::std::convert::From<super::SecondaryDnsSchemasResponseCollection>
            for SecondaryDnsSchemasResponseCollection
        {
            fn from(value: super::SecondaryDnsSchemasResponseCollection) -> Self {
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
        pub struct SecondaryDnsSchemasResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSchemasResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsSchemasResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SecondaryDnsSchemasResponseCollectionResultInfo>
            for super::SecondaryDnsSchemasResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSchemasResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSchemasResponseCollectionResultInfo>
            for SecondaryDnsSchemasResponseCollectionResultInfo
        {
            fn from(value: super::SecondaryDnsSchemasResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSchemasSingleResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsPeer>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSchemasSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsSchemasSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsPeer>>,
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

        impl ::std::convert::TryFrom<SecondaryDnsSchemasSingleResponse>
            for super::SecondaryDnsSchemasSingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSchemasSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSchemasSingleResponse>
            for SecondaryDnsSchemasSingleResponse
        {
            fn from(value: super::SecondaryDnsSchemasSingleResponse) -> Self {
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
    pub struct SecondaryDnsSecret(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsSecret {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsSecret> for ::std::string::String {
        fn from(value: SecondaryDnsSecret) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsSecret {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsSecret {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsSecret {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSingleRequestOutgoing {
            id: ::std::result::Result<super::SecondaryDnsIdentifier, ::std::string::String>,
            name: ::std::result::Result<super::SecondaryDnsName, ::std::string::String>,
            peers: ::std::result::Result<super::SecondaryDnsPeers, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSingleRequestOutgoing {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    peers: Err("no value supplied for peers".to_string()),
                }
            }
        }

        impl SecondaryDnsSingleRequestOutgoing {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn peers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsPeers>,
                T::Error: ::std::fmt::Display,
            {
                self.peers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for peers: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsSingleRequestOutgoing>
            for super::SecondaryDnsSingleRequestOutgoing
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSingleRequestOutgoing,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                    peers: value.peers?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSingleRequestOutgoing>
            for SecondaryDnsSingleRequestOutgoing
        {
            fn from(value: super::SecondaryDnsSingleRequestOutgoing) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                    peers: Ok(value.peers),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSingleResponse {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTsig>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTsig>>,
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

        impl ::std::convert::TryFrom<SecondaryDnsSingleResponse> for super::SecondaryDnsSingleResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSingleResponse> for SecondaryDnsSingleResponse {
            fn from(value: super::SecondaryDnsSingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSingleResponseIncoming {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSingleResponseIncomingResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSingleResponseIncoming {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsSingleResponseIncoming {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsSingleResponseIncomingResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsSingleResponseIncoming>
            for super::SecondaryDnsSingleResponseIncoming
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSingleResponseIncoming,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSingleResponseIncoming>
            for SecondaryDnsSingleResponseIncoming
        {
            fn from(value: super::SecondaryDnsSingleResponseIncoming) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSingleResponseIncomingResult {
            auto_refresh_seconds: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsAutoRefreshSeconds>,
                ::std::string::String,
            >,
            checked_time: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTime>,
                ::std::string::String,
            >,
            created_time: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTime>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsIdentifier>,
                ::std::string::String,
            >,
            modified_time: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTime>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsName>,
                ::std::string::String,
            >,
            peers: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsPeers>,
                ::std::string::String,
            >,
            soa_serial: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSoaSerial>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsSingleResponseIncomingResult {
            fn default() -> Self {
                Self {
                    auto_refresh_seconds: Ok(Default::default()),
                    checked_time: Ok(Default::default()),
                    created_time: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_time: Ok(Default::default()),
                    name: Ok(Default::default()),
                    peers: Ok(Default::default()),
                    soa_serial: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsSingleResponseIncomingResult {
            pub fn auto_refresh_seconds<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SecondaryDnsAutoRefreshSeconds>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.auto_refresh_seconds = value.try_into().map_err(|e| {
                    format!("error converting supplied value for auto_refresh_seconds: {e}")
                });
                self
            }
            pub fn checked_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.checked_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for checked_time: {e}"));
                self
            }
            pub fn created_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_time: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_time: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn peers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsPeers>>,
                T::Error: ::std::fmt::Display,
            {
                self.peers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for peers: {e}"));
                self
            }
            pub fn soa_serial<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsSoaSerial>>,
                T::Error: ::std::fmt::Display,
            {
                self.soa_serial = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for soa_serial: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsSingleResponseIncomingResult>
            for super::SecondaryDnsSingleResponseIncomingResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSingleResponseIncomingResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    auto_refresh_seconds: value.auto_refresh_seconds?,
                    checked_time: value.checked_time?,
                    created_time: value.created_time?,
                    id: value.id?,
                    modified_time: value.modified_time?,
                    name: value.name?,
                    peers: value.peers?,
                    soa_serial: value.soa_serial?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSingleResponseIncomingResult>
            for SecondaryDnsSingleResponseIncomingResult
        {
            fn from(value: super::SecondaryDnsSingleResponseIncomingResult) -> Self {
                Self {
                    auto_refresh_seconds: Ok(value.auto_refresh_seconds),
                    checked_time: Ok(value.checked_time),
                    created_time: Ok(value.created_time),
                    id: Ok(value.id),
                    modified_time: Ok(value.modified_time),
                    name: Ok(value.name),
                    peers: Ok(value.peers),
                    soa_serial: Ok(value.soa_serial),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSingleResponseOutgoing {
            errors: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecondaryDnsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSingleResponseOutgoingResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsSingleResponseOutgoing {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecondaryDnsSingleResponseOutgoing {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsMessages>,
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
                    ::std::option::Option<super::SecondaryDnsSingleResponseOutgoingResult>,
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

        impl ::std::convert::TryFrom<SecondaryDnsSingleResponseOutgoing>
            for super::SecondaryDnsSingleResponseOutgoing
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSingleResponseOutgoing,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSingleResponseOutgoing>
            for SecondaryDnsSingleResponseOutgoing
        {
            fn from(value: super::SecondaryDnsSingleResponseOutgoing) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsSingleResponseOutgoingResult {
            checked_time: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTime>,
                ::std::string::String,
            >,
            created_time: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTime>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsIdentifier>,
                ::std::string::String,
            >,
            last_transferred_time: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsTime>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsName>,
                ::std::string::String,
            >,
            peers: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsPeers>,
                ::std::string::String,
            >,
            soa_serial: ::std::result::Result<
                ::std::option::Option<super::SecondaryDnsSoaSerial>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecondaryDnsSingleResponseOutgoingResult {
            fn default() -> Self {
                Self {
                    checked_time: Ok(Default::default()),
                    created_time: Ok(Default::default()),
                    id: Ok(Default::default()),
                    last_transferred_time: Ok(Default::default()),
                    name: Ok(Default::default()),
                    peers: Ok(Default::default()),
                    soa_serial: Ok(Default::default()),
                }
            }
        }

        impl SecondaryDnsSingleResponseOutgoingResult {
            pub fn checked_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.checked_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for checked_time: {e}"));
                self
            }
            pub fn created_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_time: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn last_transferred_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_transferred_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for last_transferred_time: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn peers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsPeers>>,
                T::Error: ::std::fmt::Display,
            {
                self.peers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for peers: {e}"));
                self
            }
            pub fn soa_serial<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecondaryDnsSoaSerial>>,
                T::Error: ::std::fmt::Display,
            {
                self.soa_serial = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for soa_serial: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsSingleResponseOutgoingResult>
            for super::SecondaryDnsSingleResponseOutgoingResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsSingleResponseOutgoingResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    checked_time: value.checked_time?,
                    created_time: value.created_time?,
                    id: value.id?,
                    last_transferred_time: value.last_transferred_time?,
                    name: value.name?,
                    peers: value.peers?,
                    soa_serial: value.soa_serial?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsSingleResponseOutgoingResult>
            for SecondaryDnsSingleResponseOutgoingResult
        {
            fn from(value: super::SecondaryDnsSingleResponseOutgoingResult) -> Self {
                Self {
                    checked_time: Ok(value.checked_time),
                    created_time: Ok(value.created_time),
                    id: Ok(value.id),
                    last_transferred_time: Ok(value.last_transferred_time),
                    name: Ok(value.name),
                    peers: Ok(value.peers),
                    soa_serial: Ok(value.soa_serial),
                }
            }
        }

    ///`SecondaryDnsSoaSerial`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The serial number of the SOA for the given zone.",
    ///  "examples": [
    ///    2019102400.0
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsSoaSerial(pub f64);

    impl ::std::ops::Deref for SecondaryDnsSoaSerial {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsSoaSerial> for f64 {
        fn from(value: SecondaryDnsSoaSerial) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for SecondaryDnsSoaSerial {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsSoaSerial {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecondaryDnsSoaSerial {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecondaryDnsSoaSerial {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecondaryDnsSoaSerial {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecondaryDnsTsig {
            algo: ::std::result::Result<super::SecondaryDnsAlgo, ::std::string::String>,
            id: ::std::result::Result<super::SecondaryDnsSchemasIdentifier, ::std::string::String>,
            name: ::std::result::Result<super::SecondaryDnsSchemasName, ::std::string::String>,
            secret: ::std::result::Result<super::SecondaryDnsSecret, ::std::string::String>,
        }

        impl ::std::default::Default for SecondaryDnsTsig {
            fn default() -> Self {
                Self {
                    algo: Err("no value supplied for algo".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    secret: Err("no value supplied for secret".to_string()),
                }
            }
        }

        impl SecondaryDnsTsig {
            pub fn algo<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsAlgo>,
                T::Error: ::std::fmt::Display,
            {
                self.algo = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for algo: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn secret<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecondaryDnsSecret>,
                T::Error: ::std::fmt::Display,
            {
                self.secret = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secret: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecondaryDnsTsig> for super::SecondaryDnsTsig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecondaryDnsTsig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    algo: value.algo?,
                    id: value.id?,
                    name: value.name?,
                    secret: value.secret?,
                })
            }
        }

        impl ::std::convert::From<super::SecondaryDnsTsig> for SecondaryDnsTsig {
            fn from(value: super::SecondaryDnsTsig) -> Self {
                Self {
                    algo: Ok(value.algo),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    secret: Ok(value.secret),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecondaryDnsTsigId(pub ::std::string::String);

    impl ::std::ops::Deref for SecondaryDnsTsigId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecondaryDnsTsigId> for ::std::string::String {
        fn from(value: SecondaryDnsTsigId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecondaryDnsTsigId {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecondaryDnsTsigId {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecondaryDnsTsigId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
