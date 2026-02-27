use crate::spectrum::types::*;

    ///Co-location identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Co-location identifier.",
    ///  "examples": [
    ///    "PDX"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 3
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct SpectrumAggregateAnalyticsGetCurrentAggregatedAnalyticsColoName(
        ::std::string::String,
    );

    impl ::std::ops::Deref for SpectrumAggregateAnalyticsGetCurrentAggregatedAnalyticsColoName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAggregateAnalyticsGetCurrentAggregatedAnalyticsColoName>
        for ::std::string::String
    {
        fn from(value: SpectrumAggregateAnalyticsGetCurrentAggregatedAnalyticsColoName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SpectrumAggregateAnalyticsGetCurrentAggregatedAnalyticsColoName {
        type Err = crate::spectrum::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            if value.chars().count() > 3usize {
                return Err("longer than 3 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsApiResponseCommon {
            errors: ::std::result::Result<super::SpectrumAnalyticsMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::SpectrumAnalyticsMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumAnalyticsApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumAnalyticsApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsMessages>,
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

        impl ::std::convert::TryFrom<SpectrumAnalyticsApiResponseCommon>
            for super::SpectrumAnalyticsApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsApiResponseCommon>
            for SpectrumAnalyticsApiResponseCommon
        {
            fn from(value: super::SpectrumAnalyticsApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::SpectrumAnalyticsApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages:
                ::std::result::Result<super::SpectrumAnalyticsMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumAnalyticsApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumAnalyticsApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::SpectrumAnalyticsApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::SpectrumAnalyticsMessages>,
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

        impl ::std::convert::TryFrom<SpectrumAnalyticsApiResponseCommonFailure>
            for super::SpectrumAnalyticsApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsApiResponseCommonFailure>
            for SpectrumAnalyticsApiResponseCommonFailure
        {
            fn from(value: super::SpectrumAnalyticsApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<
                    super::SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumAnalyticsApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SpectrumAnalyticsApiResponseCommonFailureErrorsItem {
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
                        super::SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource,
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

        impl ::std::convert::TryFrom<SpectrumAnalyticsApiResponseCommonFailureErrorsItem>
            for super::SpectrumAnalyticsApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsApiResponseCommonFailureErrorsItem>
            for SpectrumAnalyticsApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::SpectrumAnalyticsApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource {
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

        impl ::std::convert::TryFrom<SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource>
            for super::SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource>
            for SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource
        {
            fn from(
                value: super::SpectrumAnalyticsApiResponseCommonFailureErrorsItemSource,
            ) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///`SpectrumAnalyticsApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/spectrum-analytics_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsApiResponseSingle(pub SpectrumAnalyticsApiResponseCommon);

    impl ::std::ops::Deref for SpectrumAnalyticsApiResponseSingle {
        type Target = SpectrumAnalyticsApiResponseCommon;
        fn deref(&self) -> &SpectrumAnalyticsApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsApiResponseSingle>
        for SpectrumAnalyticsApiResponseCommon
    {
        fn from(value: SpectrumAnalyticsApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsApiResponseCommon>
        for SpectrumAnalyticsApiResponseSingle
    {
        fn from(value: SpectrumAnalyticsApiResponseCommon) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsColumn {
            dimensions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            metrics: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsColumnMetrics>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumAnalyticsColumn {
            fn default() -> Self {
                Self {
                    dimensions: Ok(Default::default()),
                    metrics: Ok(Default::default()),
                }
            }
        }

        impl SpectrumAnalyticsColumn {
            pub fn dimensions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.dimensions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dimensions: {e}"));
                self
            }
            pub fn metrics<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumAnalyticsColumnMetrics>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.metrics = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metrics: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumAnalyticsColumn> for super::SpectrumAnalyticsColumn {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsColumn,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dimensions: value.dimensions?,
                    metrics: value.metrics?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsColumn> for SpectrumAnalyticsColumn {
            fn from(value: super::SpectrumAnalyticsColumn) -> Self {
                Self {
                    dimensions: Ok(value.dimensions),
                    metrics: Ok(value.metrics),
                }
            }
        }

    ///`SpectrumAnalyticsColumnMetrics`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "number"
    ///      }
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "array",
    ///        "items": {
    ///          "type": "number"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SpectrumAnalyticsColumnMetrics {
        Variant0(::std::vec::Vec<f64>),
        Variant1(::std::vec::Vec<::std::vec::Vec<f64>>),
    }

    impl ::std::convert::From<::std::vec::Vec<f64>> for SpectrumAnalyticsColumnMetrics {
        fn from(value: ::std::vec::Vec<f64>) -> Self {
            Self::Variant0(value)
        }
    }

    ///Can be used to break down the data by given attributes. Options are:
    ///
    ///Dimension                 | Name                            | Example
    ///--------------------------|---------------------------------|--------------------------
    ///event                     | Connection Event                | connect,
    /// progress, disconnect, originError, clientFiltered appID
    /// | Application ID                  | 40d67c87c6cd4b889a4fd57805225e85
    /// coloName                  | Colo Name                       | SFO
    ///ipVersion                 | IP version used by the client   | 4, 6.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Can be used to break down the data by given attributes. Options are: \n\nDimension                 | Name                            | Example\n--------------------------|---------------------------------|--------------------------\nevent                     | Connection Event                | connect, progress, disconnect, originError, clientFiltered\nappID                     | Application ID                  | 40d67c87c6cd4b889a4fd57805225e85\ncoloName                  | Colo Name                       | SFO\nipVersion                 | IP version used by the client   | 4, 6.",
    ///  "examples": [
    ///    [
    ///      "event",
    ///      "appID"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string",
    ///    "enum": [
    ///      "event",
    ///      "appID",
    ///      "coloName",
    ///      "ipVersion"
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsDimensions(pub ::std::vec::Vec<SpectrumAnalyticsDimensionsItem>);

    impl ::std::ops::Deref for SpectrumAnalyticsDimensions {
        type Target = ::std::vec::Vec<SpectrumAnalyticsDimensionsItem>;
        fn deref(&self) -> &::std::vec::Vec<SpectrumAnalyticsDimensionsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsDimensions>
        for ::std::vec::Vec<SpectrumAnalyticsDimensionsItem>
    {
        fn from(value: SpectrumAnalyticsDimensions) -> Self {
            value.0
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
    pub struct SpectrumAnalyticsIdentifier(::std::string::String);

    impl ::std::ops::Deref for SpectrumAnalyticsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsIdentifier> for ::std::string::String {
        fn from(value: SpectrumAnalyticsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SpectrumAnalyticsIdentifier {
        type Err = crate::spectrum::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumAnalyticsIdentifier {
        type Error = crate::spectrum::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SpectrumAnalyticsIdentifier {
        type Error = crate::spectrum::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SpectrumAnalyticsIdentifier {
        type Error = crate::spectrum::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SpectrumAnalyticsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::spectrum::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`SpectrumAnalyticsMessages`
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
    pub struct SpectrumAnalyticsMessages(pub ::std::vec::Vec<SpectrumAnalyticsMessagesItem>);

    impl ::std::ops::Deref for SpectrumAnalyticsMessages {
        type Target = ::std::vec::Vec<SpectrumAnalyticsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<SpectrumAnalyticsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsMessages>
        for ::std::vec::Vec<SpectrumAnalyticsMessagesItem>
    {
        fn from(value: SpectrumAnalyticsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SpectrumAnalyticsMessagesItem>>
        for SpectrumAnalyticsMessages
    {
        fn from(value: ::std::vec::Vec<SpectrumAnalyticsMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumAnalyticsMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SpectrumAnalyticsMessagesItem {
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
                    ::std::option::Option<super::SpectrumAnalyticsMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumAnalyticsMessagesItem>
            for super::SpectrumAnalyticsMessagesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsMessagesItem> for SpectrumAnalyticsMessagesItem {
            fn from(value: super::SpectrumAnalyticsMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumAnalyticsMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SpectrumAnalyticsMessagesItemSource {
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

        impl ::std::convert::TryFrom<SpectrumAnalyticsMessagesItemSource>
            for super::SpectrumAnalyticsMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsMessagesItemSource>
            for SpectrumAnalyticsMessagesItemSource
        {
            fn from(value: super::SpectrumAnalyticsMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///One or more metrics to compute. Options are:
    ///
    ///Metric                    | Name                                |
    /// Example                  | Unit
    /// --------------------------|-------------------------------------|--------------------------|--------------------------
    ///count                     | Count of total events               | 1000
    /// | Count bytesIngress              | Sum of ingress bytes
    /// | 1000                     | Sum bytesEgress               | Sum of
    /// egress bytes                 | 1000                     | Sum
    /// durationAvg               | Average connection duration         | 1.0
    /// | Time in milliseconds durationMedian            | Median connection
    /// duration          | 1.0                      | Time in milliseconds
    /// duration90th              | 90th percentile connection duration | 1.0
    /// | Time in milliseconds duration99th              | 99th percentile
    /// connection duration | 1.0                      | Time in milliseconds.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "One or more metrics to compute. Options are: \n\nMetric                    | Name                                | Example                  | Unit\n--------------------------|-------------------------------------|--------------------------|--------------------------\ncount                     | Count of total events               | 1000                     | Count\nbytesIngress              | Sum of ingress bytes                | 1000                     | Sum\nbytesEgress               | Sum of egress bytes                 | 1000                     | Sum\ndurationAvg               | Average connection duration         | 1.0                      | Time in milliseconds\ndurationMedian            | Median connection duration          | 1.0                      | Time in milliseconds\nduration90th              | 90th percentile connection duration | 1.0                      | Time in milliseconds\nduration99th              | 99th percentile connection duration | 1.0                      | Time in milliseconds.",
    ///  "examples": [
    ///    [
    ///      "count",
    ///      "bytesIngress"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string",
    ///    "enum": [
    ///      "count",
    ///      "bytesIngress",
    ///      "bytesEgress",
    ///      "durationAvg",
    ///      "durationMedian",
    ///      "duration90th",
    ///      "duration99th"
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsMetrics(pub ::std::vec::Vec<SpectrumAnalyticsMetricsItem>);

    impl ::std::ops::Deref for SpectrumAnalyticsMetrics {
        type Target = ::std::vec::Vec<SpectrumAnalyticsMetricsItem>;
        fn deref(&self) -> &::std::vec::Vec<SpectrumAnalyticsMetricsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsMetrics>
        for ::std::vec::Vec<SpectrumAnalyticsMetricsItem>
    {
        fn from(value: SpectrumAnalyticsMetrics) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsQuery {
            dimensions: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsDimensions>,
                ::std::string::String,
            >,
            filters: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsFilters>,
                ::std::string::String,
            >,
            limit: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            metrics: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsMetrics>,
                ::std::string::String,
            >,
            since: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsSince>,
                ::std::string::String,
            >,
            sort: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsSort>,
                ::std::string::String,
            >,
            until: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsUntil>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumAnalyticsQuery {
            fn default() -> Self {
                Self {
                    dimensions: Ok(Default::default()),
                    filters: Ok(Default::default()),
                    limit: Ok(Default::default()),
                    metrics: Ok(Default::default()),
                    since: Ok(Default::default()),
                    sort: Ok(Default::default()),
                    until: Ok(Default::default()),
                }
            }
        }

        impl SpectrumAnalyticsQuery {
            pub fn dimensions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumAnalyticsDimensions>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dimensions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dimensions: {e}"));
                self
            }
            pub fn filters<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumAnalyticsFilters>>,
                T::Error: ::std::fmt::Display,
            {
                self.filters = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filters: {e}"));
                self
            }
            pub fn limit<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.limit = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for limit: {e}"));
                self
            }
            pub fn metrics<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumAnalyticsMetrics>>,
                T::Error: ::std::fmt::Display,
            {
                self.metrics = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for metrics: {e}"));
                self
            }
            pub fn since<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumAnalyticsSince>>,
                T::Error: ::std::fmt::Display,
            {
                self.since = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for since: {e}"));
                self
            }
            pub fn sort<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumAnalyticsSort>>,
                T::Error: ::std::fmt::Display,
            {
                self.sort = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sort: {e}"));
                self
            }
            pub fn until<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumAnalyticsUntil>>,
                T::Error: ::std::fmt::Display,
            {
                self.until = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for until: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumAnalyticsQuery> for super::SpectrumAnalyticsQuery {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsQuery,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dimensions: value.dimensions?,
                    filters: value.filters?,
                    limit: value.limit?,
                    metrics: value.metrics?,
                    since: value.since?,
                    sort: value.sort?,
                    until: value.until?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsQuery> for SpectrumAnalyticsQuery {
            fn from(value: super::SpectrumAnalyticsQuery) -> Self {
                Self {
                    dimensions: Ok(value.dimensions),
                    filters: Ok(value.filters),
                    limit: Ok(value.limit),
                    metrics: Ok(value.metrics),
                    since: Ok(value.since),
                    sort: Ok(value.sort),
                    until: Ok(value.until),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsQueryResponseAggregate {
            errors: ::std::result::Result<super::SpectrumAnalyticsMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::SpectrumAnalyticsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::SpectrumAnalyticsQueryResponseAggregateResultItem>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumAnalyticsQueryResponseAggregate {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumAnalyticsQueryResponseAggregate {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsMessages>,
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
                    ::std::vec::Vec<super::SpectrumAnalyticsQueryResponseAggregateResultItem>,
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

        impl ::std::convert::TryFrom<SpectrumAnalyticsQueryResponseAggregate>
            for super::SpectrumAnalyticsQueryResponseAggregate
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsQueryResponseAggregate,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsQueryResponseAggregate>
            for SpectrumAnalyticsQueryResponseAggregate
        {
            fn from(value: super::SpectrumAnalyticsQueryResponseAggregate) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsQueryResponseAggregateResultItem {
            app_id:
                ::std::result::Result<super::SpectrumAnalyticsIdentifier, ::std::string::String>,
            bytes_egress: ::std::result::Result<f64, ::std::string::String>,
            bytes_ingress: ::std::result::Result<f64, ::std::string::String>,
            connections: ::std::result::Result<f64, ::std::string::String>,
            duration_avg: ::std::result::Result<f64, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumAnalyticsQueryResponseAggregateResultItem {
            fn default() -> Self {
                Self {
                    app_id: Err("no value supplied for app_id".to_string()),
                    bytes_egress: Err("no value supplied for bytes_egress".to_string()),
                    bytes_ingress: Err("no value supplied for bytes_ingress".to_string()),
                    connections: Err("no value supplied for connections".to_string()),
                    duration_avg: Err("no value supplied for duration_avg".to_string()),
                }
            }
        }

        impl SpectrumAnalyticsQueryResponseAggregateResultItem {
            pub fn app_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.app_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for app_id: {e}"));
                self
            }
            pub fn bytes_egress<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.bytes_egress = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bytes_egress: {e}"));
                self
            }
            pub fn bytes_ingress<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.bytes_ingress = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bytes_ingress: {e}"));
                self
            }
            pub fn connections<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.connections = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connections: {e}"));
                self
            }
            pub fn duration_avg<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.duration_avg = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for duration_avg: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumAnalyticsQueryResponseAggregateResultItem>
            for super::SpectrumAnalyticsQueryResponseAggregateResultItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsQueryResponseAggregateResultItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    app_id: value.app_id?,
                    bytes_egress: value.bytes_egress?,
                    bytes_ingress: value.bytes_ingress?,
                    connections: value.connections?,
                    duration_avg: value.duration_avg?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsQueryResponseAggregateResultItem>
            for SpectrumAnalyticsQueryResponseAggregateResultItem
        {
            fn from(value: super::SpectrumAnalyticsQueryResponseAggregateResultItem) -> Self {
                Self {
                    app_id: Ok(value.app_id),
                    bytes_egress: Ok(value.bytes_egress),
                    bytes_ingress: Ok(value.bytes_ingress),
                    connections: Ok(value.connections),
                    duration_avg: Ok(value.duration_avg),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsQueryResponseSingle {
            errors: ::std::result::Result<super::SpectrumAnalyticsMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::SpectrumAnalyticsMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SpectrumAnalyticsQueryResponseSingleResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumAnalyticsQueryResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumAnalyticsQueryResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsMessages>,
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
                    ::std::option::Option<super::SpectrumAnalyticsQueryResponseSingleResult>,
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

        impl ::std::convert::TryFrom<SpectrumAnalyticsQueryResponseSingle>
            for super::SpectrumAnalyticsQueryResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsQueryResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsQueryResponseSingle>
            for SpectrumAnalyticsQueryResponseSingle
        {
            fn from(value: super::SpectrumAnalyticsQueryResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumAnalyticsQueryResponseSingleResult {
            data: ::std::result::Result<
                ::std::vec::Vec<super::SpectrumAnalyticsColumn>,
                ::std::string::String,
            >,
            data_lag: ::std::result::Result<f64, ::std::string::String>,
            max: ::std::result::Result<super::SpectrumAnalyticsStat, ::std::string::String>,
            min: ::std::result::Result<super::SpectrumAnalyticsStat, ::std::string::String>,
            query: ::std::result::Result<super::SpectrumAnalyticsQuery, ::std::string::String>,
            rows: ::std::result::Result<f64, ::std::string::String>,
            time_intervals: ::std::result::Result<
                ::std::vec::Vec<::std::vec::Vec<super::SpectrumAnalyticsTimestamp>>,
                ::std::string::String,
            >,
            totals: ::std::result::Result<super::SpectrumAnalyticsStat, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumAnalyticsQueryResponseSingleResult {
            fn default() -> Self {
                Self {
                    data: Err("no value supplied for data".to_string()),
                    data_lag: Err("no value supplied for data_lag".to_string()),
                    max: Err("no value supplied for max".to_string()),
                    min: Err("no value supplied for min".to_string()),
                    query: Err("no value supplied for query".to_string()),
                    rows: Err("no value supplied for rows".to_string()),
                    time_intervals: Ok(Default::default()),
                    totals: Err("no value supplied for totals".to_string()),
                }
            }
        }

        impl SpectrumAnalyticsQueryResponseSingleResult {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SpectrumAnalyticsColumn>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for data: {e}"));
                self
            }
            pub fn data_lag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.data_lag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for data_lag: {e}"));
                self
            }
            pub fn max<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsStat>,
                T::Error: ::std::fmt::Display,
            {
                self.max = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for max: {e}"));
                self
            }
            pub fn min<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsStat>,
                T::Error: ::std::fmt::Display,
            {
                self.min = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for min: {e}"));
                self
            }
            pub fn query<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsQuery>,
                T::Error: ::std::fmt::Display,
            {
                self.query = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for query: {e}"));
                self
            }
            pub fn rows<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.rows = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rows: {e}"));
                self
            }
            pub fn time_intervals<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<::std::vec::Vec<super::SpectrumAnalyticsTimestamp>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.time_intervals = value.try_into().map_err(|e| {
                    format!("error converting supplied value for time_intervals: {e}")
                });
                self
            }
            pub fn totals<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumAnalyticsStat>,
                T::Error: ::std::fmt::Display,
            {
                self.totals = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for totals: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumAnalyticsQueryResponseSingleResult>
            for super::SpectrumAnalyticsQueryResponseSingleResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumAnalyticsQueryResponseSingleResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    data: value.data?,
                    data_lag: value.data_lag?,
                    max: value.max?,
                    min: value.min?,
                    query: value.query?,
                    rows: value.rows?,
                    time_intervals: value.time_intervals?,
                    totals: value.totals?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumAnalyticsQueryResponseSingleResult>
            for SpectrumAnalyticsQueryResponseSingleResult
        {
            fn from(value: super::SpectrumAnalyticsQueryResponseSingleResult) -> Self {
                Self {
                    data: Ok(value.data),
                    data_lag: Ok(value.data_lag),
                    max: Ok(value.max),
                    min: Ok(value.min),
                    query: Ok(value.query),
                    rows: Ok(value.rows),
                    time_intervals: Ok(value.time_intervals),
                    totals: Ok(value.totals),
                }
            }
        }

    ///`SpectrumAnalyticsSince`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "description": "Start of time interval to query, defaults to
    /// `until` - 6 hours. Timestamp must be in RFC3339 format and uses UTC
    /// unless otherwise specified."
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-analytics_timestamp"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsSince(pub SpectrumAnalyticsTimestamp);

    impl ::std::ops::Deref for SpectrumAnalyticsSince {
        type Target = SpectrumAnalyticsTimestamp;
        fn deref(&self) -> &SpectrumAnalyticsTimestamp {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsSince> for SpectrumAnalyticsTimestamp {
        fn from(value: SpectrumAnalyticsSince) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsTimestamp> for SpectrumAnalyticsSince {
        fn from(value: SpectrumAnalyticsTimestamp) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumAnalyticsSince {
        type Err = <SpectrumAnalyticsTimestamp as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumAnalyticsSince {
        type Error = <SpectrumAnalyticsTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumAnalyticsSince {
        type Error = <SpectrumAnalyticsTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumAnalyticsSince {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The sort order for the result set; sort fields must be included in
    /// `metrics` or `dimensions`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The sort order for the result set; sort fields must be
    /// included in `metrics` or `dimensions`.",
    ///  "examples": [
    ///    [
    ///      "+count",
    ///      "-bytesIngress"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsSort(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for SpectrumAnalyticsSort {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsSort> for ::std::vec::Vec<::std::string::String> {
        fn from(value: SpectrumAnalyticsSort) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for SpectrumAnalyticsSort {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`SpectrumAnalyticsStat`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "bytesEgress": 100,
    ///      "bytesIngress": 50
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "type": "number"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsStat(pub ::std::collections::HashMap<::std::string::String, f64>);

    impl ::std::ops::Deref for SpectrumAnalyticsStat {
        type Target = ::std::collections::HashMap<::std::string::String, f64>;
        fn deref(&self) -> &::std::collections::HashMap<::std::string::String, f64> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsStat>
        for ::std::collections::HashMap<::std::string::String, f64>
    {
        fn from(value: SpectrumAnalyticsStat) -> Self {
            value.0
        }
    }

    ///`SpectrumAnalyticsTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for SpectrumAnalyticsTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsTimestamp>
        for ::chrono::DateTime<::chrono::offset::Utc>
    {
        fn from(value: SpectrumAnalyticsTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SpectrumAnalyticsTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumAnalyticsTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumAnalyticsTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumAnalyticsTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`SpectrumAnalyticsUntil`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "description": "End of time interval to query, defaults to current
    /// time. Timestamp must be in RFC3339 format and uses UTC unless otherwise
    /// specified."
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-analytics_timestamp"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumAnalyticsUntil(pub SpectrumAnalyticsTimestamp);

    impl ::std::ops::Deref for SpectrumAnalyticsUntil {
        type Target = SpectrumAnalyticsTimestamp;
        fn deref(&self) -> &SpectrumAnalyticsTimestamp {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsUntil> for SpectrumAnalyticsTimestamp {
        fn from(value: SpectrumAnalyticsUntil) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumAnalyticsTimestamp> for SpectrumAnalyticsUntil {
        fn from(value: SpectrumAnalyticsTimestamp) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumAnalyticsUntil {
        type Err = <SpectrumAnalyticsTimestamp as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumAnalyticsUntil {
        type Error = <SpectrumAnalyticsTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumAnalyticsUntil {
        type Error = <SpectrumAnalyticsTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumAnalyticsUntil {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseCollection {
            errors: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigApiResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumConfigApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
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
                    ::std::option::Option<super::SpectrumConfigApiResponseCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseCollection>
            for super::SpectrumConfigApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseCollection>
            for SpectrumConfigApiResponseCollection
        {
            fn from(value: super::SpectrumConfigApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigApiResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseCollectionResultInfo>
            for super::SpectrumConfigApiResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseCollectionResultInfo>
            for SpectrumConfigApiResponseCollectionResultInfo
        {
            fn from(value: super::SpectrumConfigApiResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseCommon {
            errors: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumConfigApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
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

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseCommon>
            for super::SpectrumConfigApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseCommon>
            for SpectrumConfigApiResponseCommon
        {
            fn from(value: super::SpectrumConfigApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::SpectrumConfigApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumConfigApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::SpectrumConfigApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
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

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseCommonFailure>
            for super::SpectrumConfigApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseCommonFailure>
            for SpectrumConfigApiResponseCommonFailure
        {
            fn from(value: super::SpectrumConfigApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<
                    super::SpectrumConfigApiResponseCommonFailureErrorsItemSource,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigApiResponseCommonFailureErrorsItem {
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
                        super::SpectrumConfigApiResponseCommonFailureErrorsItemSource,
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

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseCommonFailureErrorsItem>
            for super::SpectrumConfigApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseCommonFailureErrorsItem>
            for SpectrumConfigApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::SpectrumConfigApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigApiResponseCommonFailureErrorsItemSource {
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

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseCommonFailureErrorsItemSource>
            for super::SpectrumConfigApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseCommonFailureErrorsItemSource>
            for SpectrumConfigApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::SpectrumConfigApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///`SpectrumConfigApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigApiResponseSingle(pub SpectrumConfigApiResponseCommon);

    impl ::std::ops::Deref for SpectrumConfigApiResponseSingle {
        type Target = SpectrumConfigApiResponseCommon;
        fn deref(&self) -> &SpectrumConfigApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigApiResponseSingle> for SpectrumConfigApiResponseCommon {
        fn from(value: SpectrumConfigApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumConfigApiResponseCommon> for SpectrumConfigApiResponseSingle {
        fn from(value: SpectrumConfigApiResponseCommon) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseSingleId {
            errors: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigApiResponseSingleIdResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseSingleId {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumConfigApiResponseSingleId {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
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
                    ::std::option::Option<super::SpectrumConfigApiResponseSingleIdResult>,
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

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseSingleId>
            for super::SpectrumConfigApiResponseSingleId
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseSingleId,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseSingleId>
            for SpectrumConfigApiResponseSingleId
        {
            fn from(value: super::SpectrumConfigApiResponseSingleId) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigApiResponseSingleIdResult {
            id: ::std::result::Result<super::SpectrumConfigIdentifier, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigApiResponseSingleIdResult {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl SpectrumConfigApiResponseSingleIdResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumConfigApiResponseSingleIdResult>
            for super::SpectrumConfigApiResponseSingleIdResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigApiResponseSingleIdResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigApiResponseSingleIdResult>
            for SpectrumConfigApiResponseSingleIdResult
        {
            fn from(value: super::SpectrumConfigApiResponseSingleIdResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigAppConfig {
            argo_smart_routing: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigArgoSmartRouting>,
                ::std::string::String,
            >,
            created_on: ::std::result::Result<super::SpectrumConfigCreated, ::std::string::String>,
            dns: ::std::result::Result<super::SpectrumConfigDns, ::std::string::String>,
            edge_ips: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigEdgeIps>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::SpectrumConfigAppIdentifier, ::std::string::String>,
            ip_firewall: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigIpFirewall>,
                ::std::string::String,
            >,
            modified_on:
                ::std::result::Result<super::SpectrumConfigModified, ::std::string::String>,
            origin_direct: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigOriginDirect>,
                ::std::string::String,
            >,
            origin_dns: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigOriginDns>,
                ::std::string::String,
            >,
            origin_port: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigOriginPort>,
                ::std::string::String,
            >,
            protocol: ::std::result::Result<super::SpectrumConfigProtocol, ::std::string::String>,
            proxy_protocol: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigProxyProtocol>,
                ::std::string::String,
            >,
            tls: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigTls>,
                ::std::string::String,
            >,
            traffic_type:
                ::std::result::Result<super::SpectrumConfigTrafficType, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigAppConfig {
            fn default() -> Self {
                Self {
                    argo_smart_routing: Ok(Default::default()),
                    created_on: Err("no value supplied for created_on".to_string()),
                    dns: Err("no value supplied for dns".to_string()),
                    edge_ips: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    ip_firewall: Ok(Default::default()),
                    modified_on: Err("no value supplied for modified_on".to_string()),
                    origin_direct: Ok(Default::default()),
                    origin_dns: Ok(Default::default()),
                    origin_port: Ok(Default::default()),
                    protocol: Err("no value supplied for protocol".to_string()),
                    proxy_protocol: Ok(Default::default()),
                    tls: Ok(Default::default()),
                    traffic_type: Err("no value supplied for traffic_type".to_string()),
                }
            }
        }

        impl SpectrumConfigAppConfig {
            pub fn argo_smart_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumConfigArgoSmartRouting>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.argo_smart_routing = value.try_into().map_err(|e| {
                    format!("error converting supplied value for argo_smart_routing: {e}")
                });
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigCreated>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn dns<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigDns>,
                T::Error: ::std::fmt::Display,
            {
                self.dns = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dns: {e}"));
                self
            }
            pub fn edge_ips<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigEdgeIps>>,
                T::Error: ::std::fmt::Display,
            {
                self.edge_ips = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for edge_ips: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigAppIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn ip_firewall<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigIpFirewall>>,
                T::Error: ::std::fmt::Display,
            {
                self.ip_firewall = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ip_firewall: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigModified>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn origin_direct<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumConfigOriginDirect>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.origin_direct = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for origin_direct: {e}"));
                self
            }
            pub fn origin_dns<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigOriginDns>>,
                T::Error: ::std::fmt::Display,
            {
                self.origin_dns = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for origin_dns: {e}"));
                self
            }
            pub fn origin_port<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigOriginPort>>,
                T::Error: ::std::fmt::Display,
            {
                self.origin_port = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for origin_port: {e}"));
                self
            }
            pub fn protocol<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigProtocol>,
                T::Error: ::std::fmt::Display,
            {
                self.protocol = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for protocol: {e}"));
                self
            }
            pub fn proxy_protocol<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumConfigProxyProtocol>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.proxy_protocol = value.try_into().map_err(|e| {
                    format!("error converting supplied value for proxy_protocol: {e}")
                });
                self
            }
            pub fn tls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigTls>>,
                T::Error: ::std::fmt::Display,
            {
                self.tls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tls: {e}"));
                self
            }
            pub fn traffic_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigTrafficType>,
                T::Error: ::std::fmt::Display,
            {
                self.traffic_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for traffic_type: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumConfigAppConfig> for super::SpectrumConfigAppConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigAppConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    argo_smart_routing: value.argo_smart_routing?,
                    created_on: value.created_on?,
                    dns: value.dns?,
                    edge_ips: value.edge_ips?,
                    id: value.id?,
                    ip_firewall: value.ip_firewall?,
                    modified_on: value.modified_on?,
                    origin_direct: value.origin_direct?,
                    origin_dns: value.origin_dns?,
                    origin_port: value.origin_port?,
                    protocol: value.protocol?,
                    proxy_protocol: value.proxy_protocol?,
                    tls: value.tls?,
                    traffic_type: value.traffic_type?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigAppConfig> for SpectrumConfigAppConfig {
            fn from(value: super::SpectrumConfigAppConfig) -> Self {
                Self {
                    argo_smart_routing: Ok(value.argo_smart_routing),
                    created_on: Ok(value.created_on),
                    dns: Ok(value.dns),
                    edge_ips: Ok(value.edge_ips),
                    id: Ok(value.id),
                    ip_firewall: Ok(value.ip_firewall),
                    modified_on: Ok(value.modified_on),
                    origin_direct: Ok(value.origin_direct),
                    origin_dns: Ok(value.origin_dns),
                    origin_port: Ok(value.origin_port),
                    protocol: Ok(value.protocol),
                    proxy_protocol: Ok(value.proxy_protocol),
                    tls: Ok(value.tls),
                    traffic_type: Ok(value.traffic_type),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigAppConfigCollection {
            errors: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigAppConfigCollectionResult>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigAppConfigCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigAppConfigCollection {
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

        impl SpectrumConfigAppConfigCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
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
                    ::std::option::Option<super::SpectrumConfigAppConfigCollectionResult>,
                >,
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
                    ::std::option::Option<super::SpectrumConfigAppConfigCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SpectrumConfigAppConfigCollection>
            for super::SpectrumConfigAppConfigCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigAppConfigCollection,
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

        impl ::std::convert::From<super::SpectrumConfigAppConfigCollection>
            for SpectrumConfigAppConfigCollection
        {
            fn from(value: super::SpectrumConfigAppConfigCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

    ///`SpectrumConfigAppConfigCollectionResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/spectrum-config_app_config"
    ///      }
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/spectrum-config_paygo_app_config"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SpectrumConfigAppConfigCollectionResult {
        Variant0(::std::vec::Vec<SpectrumConfigAppConfig>),
        Variant1(::std::vec::Vec<SpectrumConfigPaygoAppConfig>),
    }

    impl ::std::convert::From<::std::vec::Vec<SpectrumConfigAppConfig>>
        for SpectrumConfigAppConfigCollectionResult
    {
        fn from(value: ::std::vec::Vec<SpectrumConfigAppConfig>) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SpectrumConfigPaygoAppConfig>>
        for SpectrumConfigAppConfigCollectionResult
    {
        fn from(value: ::std::vec::Vec<SpectrumConfigPaygoAppConfig>) -> Self {
            Self::Variant1(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigAppConfigCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigAppConfigCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigAppConfigCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SpectrumConfigAppConfigCollectionResultInfo>
            for super::SpectrumConfigAppConfigCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigAppConfigCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigAppConfigCollectionResultInfo>
            for SpectrumConfigAppConfigCollectionResultInfo
        {
            fn from(value: super::SpectrumConfigAppConfigCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigAppConfigSingle {
            errors: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SpectrumConfigMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigAppConfigSingleResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigAppConfigSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpectrumConfigAppConfigSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigMessages>,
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
                    ::std::option::Option<super::SpectrumConfigAppConfigSingleResult>,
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

        impl ::std::convert::TryFrom<SpectrumConfigAppConfigSingle>
            for super::SpectrumConfigAppConfigSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigAppConfigSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigAppConfigSingle> for SpectrumConfigAppConfigSingle {
            fn from(value: super::SpectrumConfigAppConfigSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`SpectrumConfigAppConfigSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_app_config"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_paygo_app_config"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SpectrumConfigAppConfigSingleResult {
        AppConfig(SpectrumConfigAppConfig),
        PaygoAppConfig(SpectrumConfigPaygoAppConfig),
    }

    impl ::std::convert::From<SpectrumConfigAppConfig> for SpectrumConfigAppConfigSingleResult {
        fn from(value: SpectrumConfigAppConfig) -> Self {
            Self::AppConfig(value)
        }
    }

    impl ::std::convert::From<SpectrumConfigPaygoAppConfig> for SpectrumConfigAppConfigSingleResult {
        fn from(value: SpectrumConfigPaygoAppConfig) -> Self {
            Self::PaygoAppConfig(value)
        }
    }

    ///`SpectrumConfigAppIdentifier`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "description": "App identifier."
    ///    },
    ///    {
    ///      "readOnly": true
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_identifier"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigAppIdentifier(pub SpectrumConfigIdentifier);

    impl ::std::ops::Deref for SpectrumConfigAppIdentifier {
        type Target = SpectrumConfigIdentifier;
        fn deref(&self) -> &SpectrumConfigIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigAppIdentifier> for SpectrumConfigIdentifier {
        fn from(value: SpectrumConfigAppIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumConfigIdentifier> for SpectrumConfigAppIdentifier {
        fn from(value: SpectrumConfigIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigAppIdentifier {
        type Err = <SpectrumConfigIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigAppIdentifier {
        type Error = <SpectrumConfigIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigAppIdentifier {
        type Error = <SpectrumConfigIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigAppIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Enables Argo Smart Routing for this application.
    ///Notes: Only available for TCP applications with traffic_type set to
    /// "direct".
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Enables Argo Smart Routing for this
    /// application.\nNotes: Only available for TCP applications with
    /// traffic_type set to \"direct\".",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigArgoSmartRouting(pub bool);

    impl ::std::ops::Deref for SpectrumConfigArgoSmartRouting {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigArgoSmartRouting> for bool {
        fn from(value: SpectrumConfigArgoSmartRouting) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for SpectrumConfigArgoSmartRouting {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigArgoSmartRouting {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigArgoSmartRouting {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigArgoSmartRouting {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigArgoSmartRouting {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigBaseAppConfig {
            created_on: ::std::result::Result<super::SpectrumConfigCreated, ::std::string::String>,
            id: ::std::result::Result<super::SpectrumConfigAppIdentifier, ::std::string::String>,
            modified_on:
                ::std::result::Result<super::SpectrumConfigModified, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigBaseAppConfig {
            fn default() -> Self {
                Self {
                    created_on: Err("no value supplied for created_on".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Err("no value supplied for modified_on".to_string()),
                }
            }
        }

        impl SpectrumConfigBaseAppConfig {
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigCreated>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigAppIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigModified>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumConfigBaseAppConfig> for super::SpectrumConfigBaseAppConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigBaseAppConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_on: value.created_on?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigBaseAppConfig> for SpectrumConfigBaseAppConfig {
            fn from(value: super::SpectrumConfigBaseAppConfig) -> Self {
                Self {
                    created_on: Ok(value.created_on),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                }
            }
        }

    ///`SpectrumConfigCreated`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "description": "When the Application was created."
    ///    },
    ///    {
    ///      "readOnly": true
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_timestamp"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigCreated(pub SpectrumConfigTimestamp);

    impl ::std::ops::Deref for SpectrumConfigCreated {
        type Target = SpectrumConfigTimestamp;
        fn deref(&self) -> &SpectrumConfigTimestamp {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigCreated> for SpectrumConfigTimestamp {
        fn from(value: SpectrumConfigCreated) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumConfigTimestamp> for SpectrumConfigCreated {
        fn from(value: SpectrumConfigTimestamp) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigCreated {
        type Err = <SpectrumConfigTimestamp as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigCreated {
        type Error = <SpectrumConfigTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigCreated {
        type Error = <SpectrumConfigTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigCreated {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigDns {
            name: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigDnsName>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigDnsType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumConfigDns {
            fn default() -> Self {
                Self {
                    name: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigDns {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigDnsName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigDnsType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumConfigDns> for super::SpectrumConfigDns {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigDns,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigDns> for SpectrumConfigDns {
            fn from(value: super::SpectrumConfigDns) -> Self {
                Self {
                    name: Ok(value.name),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigDnsName(pub ::std::string::String);

    impl ::std::ops::Deref for SpectrumConfigDnsName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigDnsName> for ::std::string::String {
        fn from(value: SpectrumConfigDnsName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SpectrumConfigDnsName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigDnsName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SpectrumConfigDnsName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The TTL of our resolution of your DNS record in seconds.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The TTL of our resolution of your DNS record in
    /// seconds.",
    ///  "type": "integer",
    ///  "minimum": 600.0
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigDnsTtl(pub i64);

    impl ::std::ops::Deref for SpectrumConfigDnsTtl {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigDnsTtl> for i64 {
        fn from(value: SpectrumConfigDnsTtl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for SpectrumConfigDnsTtl {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigDnsTtl {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigDnsTtl {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigDnsTtl {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigDnsTtl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The anycast edge IP configuration for the hostname of this application.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The anycast edge IP configuration for the hostname of
    /// this application.",
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "connectivity": {
    ///          "description": "The IP versions supported for inbound
    /// connections on Spectrum anycast IPs.",
    ///          "examples": [
    ///            "all"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "all",
    ///            "ipv4",
    ///            "ipv6"
    ///          ]
    ///        },
    ///        "type": {
    ///          "description": "The type of edge IP configuration specified. Dynamically allocated edge IPs use Spectrum anycast IPs in accordance with the connectivity you specify. Only valid with CNAME DNS names.",
    ///          "examples": [
    ///            "dynamic"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "dynamic"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "ips": {
    ///          "description": "The array of customer owned IPs we broadcast
    /// via anycast for this hostname and application.",
    ///          "examples": [
    ///            [
    ///              "192.0.2.1"
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "description": "Edge anycast IPs.",
    ///            "examples": [
    ///              "192.0.2.1"
    ///            ],
    ///            "type": "string"
    ///          }
    ///        },
    ///        "type": {
    ///          "description": "The type of edge IP configuration specified.
    /// Statically allocated edge IPs use customer IPs in accordance with the
    /// ips array you specify. Only valid with ADDRESS DNS names.",
    ///          "examples": [
    ///            "static"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "static"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SpectrumConfigEdgeIps {
        Variant0 {
            ///The IP versions supported for inbound connections on Spectrum
            /// anycast IPs.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            connectivity: ::std::option::Option<SpectrumConfigEdgeIpsVariant0Connectivity>,
            ///The type of edge IP configuration specified. Dynamically
            /// allocated edge IPs use Spectrum anycast IPs in accordance with
            /// the connectivity you specify. Only valid with CNAME DNS names.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<SpectrumConfigEdgeIpsVariant0Type>,
        },
        Variant1 {
            ///The array of customer owned IPs we broadcast via anycast for
            /// this hostname and application.
            #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
            ips: ::std::vec::Vec<::std::string::String>,
            ///The type of edge IP configuration specified. Statically
            /// allocated edge IPs use customer IPs in accordance with the ips
            /// array you specify. Only valid with ADDRESS DNS names.
            #[serde(
                rename = "type",
                default,
                skip_serializing_if = "::std::option::Option::is_none"
            )]
            type_: ::std::option::Option<SpectrumConfigEdgeIpsVariant1Type>,
        },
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
    pub struct SpectrumConfigIdentifier(::std::string::String);

    impl ::std::ops::Deref for SpectrumConfigIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigIdentifier> for ::std::string::String {
        fn from(value: SpectrumConfigIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SpectrumConfigIdentifier {
        type Err = crate::spectrum::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigIdentifier {
        type Error = crate::spectrum::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SpectrumConfigIdentifier {
        type Error = crate::spectrum::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SpectrumConfigIdentifier {
        type Error = crate::spectrum::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::spectrum::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SpectrumConfigIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::spectrum::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Enables IP Access Rules for this application.
    ///Notes: Only available for TCP applications.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Enables IP Access Rules for this application.\nNotes:
    /// Only available for TCP applications.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigIpFirewall(pub bool);

    impl ::std::ops::Deref for SpectrumConfigIpFirewall {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigIpFirewall> for bool {
        fn from(value: SpectrumConfigIpFirewall) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for SpectrumConfigIpFirewall {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigIpFirewall {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigIpFirewall {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigIpFirewall {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigIpFirewall {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`SpectrumConfigMessages`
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
    pub struct SpectrumConfigMessages(pub ::std::vec::Vec<SpectrumConfigMessagesItem>);

    impl ::std::ops::Deref for SpectrumConfigMessages {
        type Target = ::std::vec::Vec<SpectrumConfigMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<SpectrumConfigMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigMessages> for ::std::vec::Vec<SpectrumConfigMessagesItem> {
        fn from(value: SpectrumConfigMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SpectrumConfigMessagesItem>> for SpectrumConfigMessages {
        fn from(value: ::std::vec::Vec<SpectrumConfigMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumConfigMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigMessagesItem {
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
                    ::std::option::Option<super::SpectrumConfigMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumConfigMessagesItem> for super::SpectrumConfigMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigMessagesItem> for SpectrumConfigMessagesItem {
            fn from(value: super::SpectrumConfigMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumConfigMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigMessagesItemSource {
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

        impl ::std::convert::TryFrom<SpectrumConfigMessagesItemSource>
            for super::SpectrumConfigMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigMessagesItemSource>
            for SpectrumConfigMessagesItemSource
        {
            fn from(value: super::SpectrumConfigMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///`SpectrumConfigModified`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "description": "When the Application was last modified."
    ///    },
    ///    {
    ///      "readOnly": true
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_timestamp"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigModified(pub SpectrumConfigTimestamp);

    impl ::std::ops::Deref for SpectrumConfigModified {
        type Target = SpectrumConfigTimestamp;
        fn deref(&self) -> &SpectrumConfigTimestamp {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigModified> for SpectrumConfigTimestamp {
        fn from(value: SpectrumConfigModified) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumConfigTimestamp> for SpectrumConfigModified {
        fn from(value: SpectrumConfigTimestamp) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigModified {
        type Err = <SpectrumConfigTimestamp as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigModified {
        type Error = <SpectrumConfigTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigModified {
        type Error = <SpectrumConfigTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigModified {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///List of origin IP addresses. Array may contain multiple IP addresses for
    /// load balancing.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List of origin IP addresses. Array may contain multiple
    /// IP addresses for load balancing.",
    ///  "type": "array",
    ///  "items": {
    ///    "examples": [
    ///      "tcp://127.0.0.1:8080"
    ///    ],
    ///    "type": "string",
    ///    "format": "URI"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigOriginDirect(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for SpectrumConfigOriginDirect {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigOriginDirect> for ::std::vec::Vec<::std::string::String> {
        fn from(value: SpectrumConfigOriginDirect) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for SpectrumConfigOriginDirect {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigOriginDns {
            name: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigOriginDnsName>,
                ::std::string::String,
            >,
            ttl: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigDnsTtl>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigOriginDnsType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpectrumConfigOriginDns {
            fn default() -> Self {
                Self {
                    name: Ok(Default::default()),
                    ttl: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl SpectrumConfigOriginDns {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumConfigOriginDnsName>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn ttl<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpectrumConfigDnsTtl>>,
                T::Error: ::std::fmt::Display,
            {
                self.ttl = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ttl: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumConfigOriginDnsType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumConfigOriginDns> for super::SpectrumConfigOriginDns {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigOriginDns,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    ttl: value.ttl?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigOriginDns> for SpectrumConfigOriginDns {
            fn from(value: super::SpectrumConfigOriginDns) -> Self {
                Self {
                    name: Ok(value.name),
                    ttl: Ok(value.ttl),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigOriginDnsName(pub ::std::string::String);

    impl ::std::ops::Deref for SpectrumConfigOriginDnsName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigOriginDnsName> for ::std::string::String {
        fn from(value: SpectrumConfigOriginDnsName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SpectrumConfigOriginDnsName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigOriginDnsName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SpectrumConfigOriginDnsName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The destination port at the origin. Only specified in conjunction with
    /// origin_dns. May use an integer to specify a single origin port, for
    /// example `1000`, or a string to specify a range of origin ports, for
    /// example `"1000-2000"`. Notes: If specifying a port range, the number
    /// of ports in the range must match the number of ports specified in the
    /// "protocol" field.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The destination port at the origin. Only specified in
    /// conjunction with origin_dns. May use an integer to specify a single
    /// origin port, for example `1000`, or a string to specify a range of
    /// origin ports, for example `\"1000-2000\"`.\nNotes: If specifying a port
    /// range, the number of ports in the range must match the number of ports
    /// specified in the \"protocol\" field.",
    ///  "examples": [
    ///    22
    ///  ],
    ///  "anyOf": [
    ///    {
    ///      "type": "integer"
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ],
    ///  "maximum": 65535.0,
    ///  "minimum": 1.0
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SpectrumConfigOriginPort {
        Variant0(::std::num::NonZeroU64),
        Variant1(::std::string::String),
    }

    impl ::std::fmt::Display for SpectrumConfigOriginPort {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::Variant0(x) => x.fmt(f),
                Self::Variant1(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<::std::num::NonZeroU64> for SpectrumConfigOriginPort {
        fn from(value: ::std::num::NonZeroU64) -> Self {
            Self::Variant0(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpectrumConfigPaygoAppConfig {
            created_on: ::std::result::Result<super::SpectrumConfigCreated, ::std::string::String>,
            dns: ::std::result::Result<super::SpectrumConfigDns, ::std::string::String>,
            id: ::std::result::Result<super::SpectrumConfigAppIdentifier, ::std::string::String>,
            modified_on:
                ::std::result::Result<super::SpectrumConfigModified, ::std::string::String>,
            origin_direct: ::std::result::Result<
                ::std::option::Option<super::SpectrumConfigOriginDirect>,
                ::std::string::String,
            >,
            protocol: ::std::result::Result<super::SpectrumConfigProtocol, ::std::string::String>,
        }

        impl ::std::default::Default for SpectrumConfigPaygoAppConfig {
            fn default() -> Self {
                Self {
                    created_on: Err("no value supplied for created_on".to_string()),
                    dns: Err("no value supplied for dns".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Err("no value supplied for modified_on".to_string()),
                    origin_direct: Ok(Default::default()),
                    protocol: Err("no value supplied for protocol".to_string()),
                }
            }
        }

        impl SpectrumConfigPaygoAppConfig {
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigCreated>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn dns<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigDns>,
                T::Error: ::std::fmt::Display,
            {
                self.dns = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dns: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigAppIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigModified>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn origin_direct<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpectrumConfigOriginDirect>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.origin_direct = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for origin_direct: {e}"));
                self
            }
            pub fn protocol<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpectrumConfigProtocol>,
                T::Error: ::std::fmt::Display,
            {
                self.protocol = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for protocol: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpectrumConfigPaygoAppConfig> for super::SpectrumConfigPaygoAppConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpectrumConfigPaygoAppConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_on: value.created_on?,
                    dns: value.dns?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    origin_direct: value.origin_direct?,
                    protocol: value.protocol?,
                })
            }
        }

        impl ::std::convert::From<super::SpectrumConfigPaygoAppConfig> for SpectrumConfigPaygoAppConfig {
            fn from(value: super::SpectrumConfigPaygoAppConfig) -> Self {
                Self {
                    created_on: Ok(value.created_on),
                    dns: Ok(value.dns),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    origin_direct: Ok(value.origin_direct),
                    protocol: Ok(value.protocol),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigProtocol(pub ::std::string::String);

    impl ::std::ops::Deref for SpectrumConfigProtocol {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigProtocol> for ::std::string::String {
        fn from(value: SpectrumConfigProtocol) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SpectrumConfigProtocol {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigProtocol {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SpectrumConfigProtocol {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`SpectrumConfigTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for SpectrumConfigTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: SpectrumConfigTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for SpectrumConfigTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`SpectrumConfigUpdateAppConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_app_config"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_paygo_app_config"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SpectrumConfigUpdateAppConfig {
        AppConfig(SpectrumConfigAppConfig),
        PaygoAppConfig(SpectrumConfigPaygoAppConfig),
    }

    impl ::std::convert::From<SpectrumConfigAppConfig> for SpectrumConfigUpdateAppConfig {
        fn from(value: SpectrumConfigAppConfig) -> Self {
            Self::AppConfig(value)
        }
    }

    impl ::std::convert::From<SpectrumConfigPaygoAppConfig> for SpectrumConfigUpdateAppConfig {
        fn from(value: SpectrumConfigPaygoAppConfig) -> Self {
            Self::PaygoAppConfig(value)
        }
    }

    impl ::std::convert::From<SpectrumConfigZoneIdentifier> for SpectrumConfigIdentifier {
        fn from(value: SpectrumConfigZoneIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumConfigIdentifier> for SpectrumConfigZoneIdentifier {
        fn from(value: SpectrumConfigIdentifier) -> Self {
            Self(value)
        }
    }
