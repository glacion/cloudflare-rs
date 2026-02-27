use crate::audit::types::*;

    ///`AuditLogsGetAccountAuditLogsBefore`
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
    pub enum AuditLogsGetAccountAuditLogsBefore {
        Variant0(::chrono::naive::NaiveDate),
        Variant1(::chrono::DateTime<::chrono::offset::Utc>),
    }

    impl ::std::str::FromStr for AuditLogsGetAccountAuditLogsBefore {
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

    impl ::std::convert::TryFrom<&str> for AuditLogsGetAccountAuditLogsBefore {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AuditLogsGetAccountAuditLogsBefore {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AuditLogsGetAccountAuditLogsBefore {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for AuditLogsGetAccountAuditLogsBefore {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::Variant0(x) => x.fmt(f),
                Self::Variant1(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<::chrono::naive::NaiveDate> for AuditLogsGetAccountAuditLogsBefore {
        fn from(value: ::chrono::naive::NaiveDate) -> Self {
            Self::Variant0(value)
        }
    }

    ///`AuditLogsGetAccountAuditLogsSince`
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
    pub enum AuditLogsGetAccountAuditLogsSince {
        Variant0(::chrono::naive::NaiveDate),
        Variant1(::chrono::DateTime<::chrono::offset::Utc>),
    }

    impl ::std::str::FromStr for AuditLogsGetAccountAuditLogsSince {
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

    impl ::std::convert::TryFrom<&str> for AuditLogsGetAccountAuditLogsSince {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AuditLogsGetAccountAuditLogsSince {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AuditLogsGetAccountAuditLogsSince {
        type Error = crate::audit::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::audit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for AuditLogsGetAccountAuditLogsSince {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::Variant0(x) => x.fmt(f),
                Self::Variant1(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<::chrono::naive::NaiveDate> for AuditLogsGetAccountAuditLogsSince {
        fn from(value: ::chrono::naive::NaiveDate) -> Self {
            Self::Variant0(value)
        }
    }
