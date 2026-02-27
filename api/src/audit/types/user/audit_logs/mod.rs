use crate::audit::types::*;

    ///`AuditLogsGetUserAuditLogsBefore`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "description": "Limits the returned results to logs older than the
    /// specified date. A `full-date` that conforms to RFC3339.",
    ///      "examples": [
    ///        "2019-04-30"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    {
    ///      "description": "Limits the returned results to logs older than the
    /// specified date. A `date-time` that conforms to RFC3339.",
    ///      "examples": [
    ///        "2019-04-30T01:12:20Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AuditLogsGetUserAuditLogsBefore {
        Variant0(::chrono::naive::NaiveDate),
        Variant1(::chrono::DateTime<::chrono::offset::Utc>),
    }

    impl ::std::str::FromStr for AuditLogsGetUserAuditLogsBefore {
        type Err = crate::audit::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            if let Ok(v) = value.parse() {
                Ok(Self::Variant0(v))
            } else if let Ok(v) = value.parse() {
                Ok(Self::Variant1(v))
            } else {
                Err("string conversion failed for all variants".into())
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for AuditLogsGetUserAuditLogsBefore {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AuditLogsGetUserAuditLogsBefore {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AuditLogsGetUserAuditLogsBefore {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for AuditLogsGetUserAuditLogsBefore {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::Variant0(x) => x.fmt(f),
                Self::Variant1(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<::chrono::naive::NaiveDate> for AuditLogsGetUserAuditLogsBefore {
        fn from(value: ::chrono::naive::NaiveDate) -> Self {
            Self::Variant0(value)
        }
    }

    ///`AuditLogsGetUserAuditLogsSince`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "description": "Limits the returned results to logs newer than the
    /// specified date. A `full-date` that conforms to RFC3339.",
    ///      "examples": [
    ///        "2019-04-30"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    {
    ///      "description": "Limits the returned results to logs newer than the
    /// specified date. A `date-time` that conforms to RFC3339.",
    ///      "examples": [
    ///        "2019-04-30T01:12:20Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AuditLogsGetUserAuditLogsSince {
        Variant0(::chrono::naive::NaiveDate),
        Variant1(::chrono::DateTime<::chrono::offset::Utc>),
    }

    impl ::std::str::FromStr for AuditLogsGetUserAuditLogsSince {
        type Err = crate::audit::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            if let Ok(v) = value.parse() {
                Ok(Self::Variant0(v))
            } else if let Ok(v) = value.parse() {
                Ok(Self::Variant1(v))
            } else {
                Err("string conversion failed for all variants".into())
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for AuditLogsGetUserAuditLogsSince {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AuditLogsGetUserAuditLogsSince {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AuditLogsGetUserAuditLogsSince {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for AuditLogsGetUserAuditLogsSince {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::Variant0(x) => x.fmt(f),
                Self::Variant1(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<::chrono::naive::NaiveDate> for AuditLogsGetUserAuditLogsSince {
        fn from(value: ::chrono::naive::NaiveDate) -> Self {
            Self::Variant0(value)
        }
    }
