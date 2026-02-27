use crate::archive::types::*;

    ///`ArchiveSecurityCenterInsightBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "dismiss": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ArchiveSecurityCenterInsightBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dismiss: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for ArchiveSecurityCenterInsightBody {
        fn default() -> Self {
            Self {
                dismiss: Default::default(),
            }
        }
    }

    impl ArchiveSecurityCenterInsightBody {
        pub fn builder() -> crate::archive::builder::ArchiveSecurityCenterInsightBody {
            Default::default()
        }
    }

    ///`ArchiveSecurityCenterInsightDeprecatedBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "dismiss": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ArchiveSecurityCenterInsightDeprecatedBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dismiss: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for ArchiveSecurityCenterInsightDeprecatedBody {
        fn default() -> Self {
            Self {
                dismiss: Default::default(),
            }
        }
    }

    impl ArchiveSecurityCenterInsightDeprecatedBody {
        pub fn builder() -> crate::archive::builder::ArchiveSecurityCenterInsightDeprecatedBody {
            Default::default()
        }
    }

    ///`ArchiveZoneSecurityCenterInsightBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "dismiss": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ArchiveZoneSecurityCenterInsightBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dismiss: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for ArchiveZoneSecurityCenterInsightBody {
        fn default() -> Self {
            Self {
                dismiss: Default::default(),
            }
        }
    }

    impl ArchiveZoneSecurityCenterInsightBody {
        pub fn builder() -> crate::archive::builder::ArchiveZoneSecurityCenterInsightBody {
            Default::default()
        }
    }
