use crate::waf::types::*;

    ///Defines the available states for the rule group.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the available states for the rule group.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    [
    ///      "on",
    ///      "off"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/waf-managed-rules_mode"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesAllowedModes(pub ::std::vec::Vec<WafManagedRulesMode>);

    impl ::std::ops::Deref for WafManagedRulesAllowedModes {
        type Target = ::std::vec::Vec<WafManagedRulesMode>;
        fn deref(&self) -> &::std::vec::Vec<WafManagedRulesMode> {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesAllowedModes> for ::std::vec::Vec<WafManagedRulesMode> {
        fn from(value: WafManagedRulesAllowedModes) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<WafManagedRulesMode>> for WafManagedRulesAllowedModes {
        fn from(value: ::std::vec::Vec<WafManagedRulesMode>) -> Self {
            Self(value)
        }
    }

    ///Defines the available modes for the current WAF rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the available modes for the current WAF rule.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    [
    ///      "on",
    ///      "off"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "$ref":
    /// "#/components/schemas/waf-managed-rules_mode_allow_traditional"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesAllowedModesAllowTraditional(
        pub ::std::vec::Vec<WafManagedRulesModeAllowTraditional>,
    );

    impl ::std::ops::Deref for WafManagedRulesAllowedModesAllowTraditional {
        type Target = ::std::vec::Vec<WafManagedRulesModeAllowTraditional>;
        fn deref(&self) -> &::std::vec::Vec<WafManagedRulesModeAllowTraditional> {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesAllowedModesAllowTraditional>
        for ::std::vec::Vec<WafManagedRulesModeAllowTraditional>
    {
        fn from(value: WafManagedRulesAllowedModesAllowTraditional) -> Self {
            value.0
        }
    }

    ///Defines the available modes for the current WAF rule. Applies to anomaly
    /// detection WAF rules.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the available modes for the current WAF rule.
    /// Applies to anomaly detection WAF rules.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    [
    ///      "on",
    ///      "off"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/waf-managed-rules_mode_anomaly"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesAllowedModesAnomaly(pub ::std::vec::Vec<WafManagedRulesModeAnomaly>);

    impl ::std::ops::Deref for WafManagedRulesAllowedModesAnomaly {
        type Target = ::std::vec::Vec<WafManagedRulesModeAnomaly>;
        fn deref(&self) -> &::std::vec::Vec<WafManagedRulesModeAnomaly> {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesAllowedModesAnomaly>
        for ::std::vec::Vec<WafManagedRulesModeAnomaly>
    {
        fn from(value: WafManagedRulesAllowedModesAnomaly) -> Self {
            value.0
        }
    }

    ///Defines the list of possible actions of the WAF rule when it is
    /// triggered.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the list of possible actions of the WAF rule
    /// when it is triggered.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    [
    ///      "default",
    ///      "disable",
    ///      "simulate",
    ///      "block",
    ///      "challenge"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "$ref":
    /// "#/components/schemas/waf-managed-rules_mode_deny_traditional"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesAllowedModesDenyTraditional(
        pub ::std::vec::Vec<WafManagedRulesModeDenyTraditional>,
    );

    impl ::std::ops::Deref for WafManagedRulesAllowedModesDenyTraditional {
        type Target = ::std::vec::Vec<WafManagedRulesModeDenyTraditional>;
        fn deref(&self) -> &::std::vec::Vec<WafManagedRulesModeDenyTraditional> {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesAllowedModesDenyTraditional>
        for ::std::vec::Vec<WafManagedRulesModeDenyTraditional>
    {
        fn from(value: WafManagedRulesAllowedModesDenyTraditional) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesAnomalyRule {
            allowed_modes: ::std::result::Result<
                super::WafManagedRulesAllowedModesAnomaly,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                super::WafManagedRulesSchemasDescription,
                ::std::string::String,
            >,
            group: ::std::result::Result<
                super::WafManagedRulesAnomalyRuleGroup,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                super::WafManagedRulesRuleComponentsSchemasIdentifier,
                ::std::string::String,
            >,
            mode: ::std::result::Result<super::WafManagedRulesModeAnomaly, ::std::string::String>,
            package_id:
                ::std::result::Result<super::WafManagedRulesIdentifier, ::std::string::String>,
            priority: ::std::result::Result<super::WafManagedRulesPriority, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesAnomalyRule {
            fn default() -> Self {
                Self {
                    allowed_modes: Err("no value supplied for allowed_modes".to_string()),
                    description: Err("no value supplied for description".to_string()),
                    group: Err("no value supplied for group".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    mode: Err("no value supplied for mode".to_string()),
                    package_id: Err("no value supplied for package_id".to_string()),
                    priority: Err("no value supplied for priority".to_string()),
                }
            }
        }

        impl WafManagedRulesAnomalyRule {
            pub fn allowed_modes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesAllowedModesAnomaly>,
                T::Error: ::std::fmt::Display,
            {
                self.allowed_modes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allowed_modes: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesSchemasDescription>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn group<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesAnomalyRuleGroup>,
                T::Error: ::std::fmt::Display,
            {
                self.group = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for group: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesRuleComponentsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesModeAnomaly>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
            pub fn package_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.package_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for package_id: {e}"));
                self
            }
            pub fn priority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesPriority>,
                T::Error: ::std::fmt::Display,
            {
                self.priority = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for priority: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesAnomalyRule> for super::WafManagedRulesAnomalyRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesAnomalyRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allowed_modes: value.allowed_modes?,
                    description: value.description?,
                    group: value.group?,
                    id: value.id?,
                    mode: value.mode?,
                    package_id: value.package_id?,
                    priority: value.priority?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesAnomalyRule> for WafManagedRulesAnomalyRule {
            fn from(value: super::WafManagedRulesAnomalyRule) -> Self {
                Self {
                    allowed_modes: Ok(value.allowed_modes),
                    description: Ok(value.description),
                    group: Ok(value.group),
                    id: Ok(value.id),
                    mode: Ok(value.mode),
                    package_id: Ok(value.package_id),
                    priority: Ok(value.priority),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesAnomalyRuleGroup {
            id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafManagedRulesAnomalyRuleGroup {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl WafManagedRulesAnomalyRuleGroup {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesAnomalyRuleGroup>
            for super::WafManagedRulesAnomalyRuleGroup
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesAnomalyRuleGroup,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesAnomalyRuleGroup>
            for WafManagedRulesAnomalyRuleGroup
        {
            fn from(value: super::WafManagedRulesAnomalyRuleGroup) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesApiResponseCollection {
            errors: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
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
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesResultInfo>>,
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

        impl ::std::convert::TryFrom<WafManagedRulesApiResponseCollection>
            for super::WafManagedRulesApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesApiResponseCollection,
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

        impl ::std::convert::From<super::WafManagedRulesApiResponseCollection>
            for WafManagedRulesApiResponseCollection
        {
            fn from(value: super::WafManagedRulesApiResponseCollection) -> Self {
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
        pub struct WafManagedRulesApiResponseCommon {
            errors: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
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

        impl ::std::convert::TryFrom<WafManagedRulesApiResponseCommon>
            for super::WafManagedRulesApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesApiResponseCommon>
            for WafManagedRulesApiResponseCommon
        {
            fn from(value: super::WafManagedRulesApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::WafManagedRulesApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::WafManagedRulesApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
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

        impl ::std::convert::TryFrom<WafManagedRulesApiResponseCommonFailure>
            for super::WafManagedRulesApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesApiResponseCommonFailure>
            for WafManagedRulesApiResponseCommonFailure
        {
            fn from(value: super::WafManagedRulesApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl WafManagedRulesApiResponseCommonFailureErrorsItem {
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

        impl ::std::convert::TryFrom<WafManagedRulesApiResponseCommonFailureErrorsItem>
            for super::WafManagedRulesApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesApiResponseCommonFailureErrorsItem>
            for WafManagedRulesApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::WafManagedRulesApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesApiResponseSingle {
            errors: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafManagedRulesApiResponseSingleResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesApiResponseSingleResult>,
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

        impl ::std::convert::TryFrom<WafManagedRulesApiResponseSingle>
            for super::WafManagedRulesApiResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesApiResponseSingle>
            for WafManagedRulesApiResponseSingle
        {
            fn from(value: super::WafManagedRulesApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`WafManagedRulesApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ]
    ///    },
    ///    {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafManagedRulesApiResponseSingleResult {
        Variant0(
            ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        ),
        Variant1(::std::option::Option<::std::string::String>),
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesBase {
            description: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesSchemasDescription>,
                ::std::string::String,
            >,
            group: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesBaseGroup>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesRuleComponentsSchemasIdentifier>,
                ::std::string::String,
            >,
            package_id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesIdentifier>,
                ::std::string::String,
            >,
            priority: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesPriority>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafManagedRulesBase {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    group: Ok(Default::default()),
                    id: Ok(Default::default()),
                    package_id: Ok(Default::default()),
                    priority: Ok(Default::default()),
                }
            }
        }

        impl WafManagedRulesBase {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesSchemasDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn group<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesBaseGroup>>,
                T::Error: ::std::fmt::Display,
            {
                self.group = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for group: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesRuleComponentsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn package_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.package_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for package_id: {e}"));
                self
            }
            pub fn priority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesPriority>>,
                T::Error: ::std::fmt::Display,
            {
                self.priority = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for priority: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesBase> for super::WafManagedRulesBase {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesBase,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    group: value.group?,
                    id: value.id?,
                    package_id: value.package_id?,
                    priority: value.priority?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesBase> for WafManagedRulesBase {
            fn from(value: super::WafManagedRulesBase) -> Self {
                Self {
                    description: Ok(value.description),
                    group: Ok(value.group),
                    id: Ok(value.id),
                    package_id: Ok(value.package_id),
                    priority: Ok(value.priority),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesBaseGroup {
            id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafManagedRulesBaseGroup {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl WafManagedRulesBaseGroup {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesBaseGroup> for super::WafManagedRulesBaseGroup {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesBaseGroup,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesBaseGroup> for WafManagedRulesBaseGroup {
            fn from(value: super::WafManagedRulesBaseGroup) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

    ///Defines the unique identifier of the rule group.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the unique identifier of the rule group.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "de677e5818985db1285d0e80225f06e5"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct WafManagedRulesComponentsSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for WafManagedRulesComponentsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesComponentsSchemasIdentifier> for ::std::string::String {
        fn from(value: WafManagedRulesComponentsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WafManagedRulesComponentsSchemasIdentifier {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafManagedRulesComponentsSchemasIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafManagedRulesComponentsSchemasIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WafManagedRulesComponentsSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waf::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Defines an informative summary of what the rule group does.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines an informative summary of what the rule group
    /// does.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "Group designed to protect against IP addresses that are a threat and
    /// typically used to launch DDoS attacks"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesDescription(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for WafManagedRulesDescription {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesDescription>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: WafManagedRulesDescription) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesGroup {
            description: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                ::std::string::String,
            >,
            modified_rules_count: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesModifiedRulesCount>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesName>,
                ::std::string::String,
            >,
            package_id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesIdentifier>,
                ::std::string::String,
            >,
            rules_count: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesRulesCount>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafManagedRulesGroup {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_rules_count: Ok(Default::default()),
                    name: Ok(Default::default()),
                    package_id: Ok(Default::default()),
                    rules_count: Ok(Default::default()),
                }
            }
        }

        impl WafManagedRulesGroup {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_rules_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesModifiedRulesCount>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_rules_count = value.try_into().map_err(|e| {
                    format!("error converting supplied value for modified_rules_count: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn package_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.package_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for package_id: {e}"));
                self
            }
            pub fn rules_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesRulesCount>>,
                T::Error: ::std::fmt::Display,
            {
                self.rules_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules_count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesGroup> for super::WafManagedRulesGroup {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesGroup,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    id: value.id?,
                    modified_rules_count: value.modified_rules_count?,
                    name: value.name?,
                    package_id: value.package_id?,
                    rules_count: value.rules_count?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesGroup> for WafManagedRulesGroup {
            fn from(value: super::WafManagedRulesGroup) -> Self {
                Self {
                    description: Ok(value.description),
                    id: Ok(value.id),
                    modified_rules_count: Ok(value.modified_rules_count),
                    name: Ok(value.name),
                    package_id: Ok(value.package_id),
                    rules_count: Ok(value.rules_count),
                }
            }
        }

    ///Defines the unique identifier of a WAF package.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the unique identifier of a WAF package.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "a25a9a7e9c00afc1fb2e0245519d725b"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct WafManagedRulesIdentifier(::std::string::String);

    impl ::std::ops::Deref for WafManagedRulesIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesIdentifier> for ::std::string::String {
        fn from(value: WafManagedRulesIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WafManagedRulesIdentifier {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafManagedRulesIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafManagedRulesIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafManagedRulesIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WafManagedRulesIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waf::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`WafManagedRulesMessages`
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
    ///      "message": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesMessages(pub ::std::vec::Vec<WafManagedRulesMessagesItem>);

    impl ::std::ops::Deref for WafManagedRulesMessages {
        type Target = ::std::vec::Vec<WafManagedRulesMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<WafManagedRulesMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesMessages>
        for ::std::vec::Vec<WafManagedRulesMessagesItem>
    {
        fn from(value: WafManagedRulesMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<WafManagedRulesMessagesItem>>
        for WafManagedRulesMessages
    {
        fn from(value: ::std::vec::Vec<WafManagedRulesMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl WafManagedRulesMessagesItem {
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

        impl ::std::convert::TryFrom<WafManagedRulesMessagesItem> for super::WafManagedRulesMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesMessagesItem> for WafManagedRulesMessagesItem {
            fn from(value: super::WafManagedRulesMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum WafManagedRulesMode {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for WafManagedRulesMode {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for WafManagedRulesMode {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WafManagedRulesMode {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafManagedRulesMode {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafManagedRulesMode {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`WafManagedRulesModifiedRulesCount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the number of rules within the group that have
    /// been modified from their default configuration.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    2
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesModifiedRulesCount(pub f64);

    impl ::std::ops::Deref for WafManagedRulesModifiedRulesCount {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesModifiedRulesCount> for f64 {
        fn from(value: WafManagedRulesModifiedRulesCount) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for WafManagedRulesModifiedRulesCount {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WafManagedRulesModifiedRulesCount {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafManagedRulesModifiedRulesCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WafManagedRulesModifiedRulesCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WafManagedRulesModifiedRulesCount {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl WafManagedRulesResultInfo {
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

        impl ::std::convert::TryFrom<WafManagedRulesResultInfo> for super::WafManagedRulesResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesResultInfo> for WafManagedRulesResultInfo {
            fn from(value: super::WafManagedRulesResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

    ///`WafManagedRulesRule`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/waf-managed-rules_anomaly_rule"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/waf-managed-rules_traditional_deny_rule"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/waf-managed-rules_traditional_allow_rule"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafManagedRulesRule {
        AnomalyRule(WafManagedRulesAnomalyRule),
        TraditionalDenyRule(WafManagedRulesTraditionalDenyRule),
        TraditionalAllowRule(WafManagedRulesTraditionalAllowRule),
    }

    impl ::std::convert::From<WafManagedRulesAnomalyRule> for WafManagedRulesRule {
        fn from(value: WafManagedRulesAnomalyRule) -> Self {
            Self::AnomalyRule(value)
        }
    }

    impl ::std::convert::From<WafManagedRulesTraditionalDenyRule> for WafManagedRulesRule {
        fn from(value: WafManagedRulesTraditionalDenyRule) -> Self {
            Self::TraditionalDenyRule(value)
        }
    }

    impl ::std::convert::From<WafManagedRulesTraditionalAllowRule> for WafManagedRulesRule {
        fn from(value: WafManagedRulesTraditionalAllowRule) -> Self {
            Self::TraditionalAllowRule(value)
        }
    }

    ///Defines the unique identifier of the WAF rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the unique identifier of the WAF rule.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "f939de3be84e66e757adcdcb87908023"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct WafManagedRulesRuleComponentsSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for WafManagedRulesRuleComponentsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesRuleComponentsSchemasIdentifier>
        for ::std::string::String
    {
        fn from(value: WafManagedRulesRuleComponentsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WafManagedRulesRuleComponentsSchemasIdentifier {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafManagedRulesRuleComponentsSchemasIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WafManagedRulesRuleComponentsSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waf::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesRuleGroupResponseCollection {
            errors: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::WafManagedRulesSchemasGroup>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesRuleGroupResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesRuleGroupResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::WafManagedRulesSchemasGroup>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesResultInfo>>,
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

        impl ::std::convert::TryFrom<WafManagedRulesRuleGroupResponseCollection>
            for super::WafManagedRulesRuleGroupResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesRuleGroupResponseCollection,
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

        impl ::std::convert::From<super::WafManagedRulesRuleGroupResponseCollection>
            for WafManagedRulesRuleGroupResponseCollection
        {
            fn from(value: super::WafManagedRulesRuleGroupResponseCollection) -> Self {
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
        pub struct WafManagedRulesRuleGroupResponseSingle {
            errors: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesRuleGroupResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesRuleGroupResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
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
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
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

        impl ::std::convert::TryFrom<WafManagedRulesRuleGroupResponseSingle>
            for super::WafManagedRulesRuleGroupResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesRuleGroupResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesRuleGroupResponseSingle>
            for WafManagedRulesRuleGroupResponseSingle
        {
            fn from(value: super::WafManagedRulesRuleGroupResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesRuleResponseCollection {
            errors: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::WafManagedRulesRule>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesRuleResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesRuleResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::WafManagedRulesRule>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesResultInfo>>,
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

        impl ::std::convert::TryFrom<WafManagedRulesRuleResponseCollection>
            for super::WafManagedRulesRuleResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesRuleResponseCollection,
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

        impl ::std::convert::From<super::WafManagedRulesRuleResponseCollection>
            for WafManagedRulesRuleResponseCollection
        {
            fn from(value: super::WafManagedRulesRuleResponseCollection) -> Self {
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
        pub struct WafManagedRulesRuleResponseSingle {
            errors: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WafManagedRulesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesRuleResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafManagedRulesRuleResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMessages>,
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
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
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

        impl ::std::convert::TryFrom<WafManagedRulesRuleResponseSingle>
            for super::WafManagedRulesRuleResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesRuleResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesRuleResponseSingle>
            for WafManagedRulesRuleResponseSingle
        {
            fn from(value: super::WafManagedRulesRuleResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`WafManagedRulesRulesCount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the number of rules in the current rule
    /// group.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    10
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesRulesCount(pub f64);

    impl ::std::ops::Deref for WafManagedRulesRulesCount {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesRulesCount> for f64 {
        fn from(value: WafManagedRulesRulesCount) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for WafManagedRulesRulesCount {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WafManagedRulesRulesCount {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafManagedRulesRulesCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WafManagedRulesRulesCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WafManagedRulesRulesCount {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WafManagedRulesSchemasBase`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/waf-managed-rules_base"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafManagedRulesSchemasBase(pub WafManagedRulesBase);

    impl ::std::ops::Deref for WafManagedRulesSchemasBase {
        type Target = WafManagedRulesBase;
        fn deref(&self) -> &WafManagedRulesBase {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesSchemasBase> for WafManagedRulesBase {
        fn from(value: WafManagedRulesSchemasBase) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<WafManagedRulesBase> for WafManagedRulesSchemasBase {
        fn from(value: WafManagedRulesBase) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesSchemasGroup {
            allowed_modes: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesAllowedModes>,
                ::std::string::String,
            >,
            description:
                ::std::result::Result<super::WafManagedRulesDescription, ::std::string::String>,
            id: ::std::result::Result<
                super::WafManagedRulesComponentsSchemasIdentifier,
                ::std::string::String,
            >,
            mode: ::std::result::Result<super::WafManagedRulesMode, ::std::string::String>,
            modified_rules_count: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesModifiedRulesCount>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::WafManagedRulesName, ::std::string::String>,
            package_id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesIdentifier>,
                ::std::string::String,
            >,
            rules_count:
                ::std::result::Result<super::WafManagedRulesRulesCount, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesSchemasGroup {
            fn default() -> Self {
                Self {
                    allowed_modes: Ok(Default::default()),
                    description: Err("no value supplied for description".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    mode: Err("no value supplied for mode".to_string()),
                    modified_rules_count: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    package_id: Ok(Default::default()),
                    rules_count: Err("no value supplied for rules_count".to_string()),
                }
            }
        }

        impl WafManagedRulesSchemasGroup {
            pub fn allowed_modes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesAllowedModes>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.allowed_modes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allowed_modes: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesDescription>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesComponentsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesMode>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
            pub fn modified_rules_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesModifiedRulesCount>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_rules_count = value.try_into().map_err(|e| {
                    format!("error converting supplied value for modified_rules_count: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn package_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.package_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for package_id: {e}"));
                self
            }
            pub fn rules_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesRulesCount>,
                T::Error: ::std::fmt::Display,
            {
                self.rules_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules_count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesSchemasGroup> for super::WafManagedRulesSchemasGroup {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesSchemasGroup,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allowed_modes: value.allowed_modes?,
                    description: value.description?,
                    id: value.id?,
                    mode: value.mode?,
                    modified_rules_count: value.modified_rules_count?,
                    name: value.name?,
                    package_id: value.package_id?,
                    rules_count: value.rules_count?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesSchemasGroup> for WafManagedRulesSchemasGroup {
            fn from(value: super::WafManagedRulesSchemasGroup) -> Self {
                Self {
                    allowed_modes: Ok(value.allowed_modes),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    mode: Ok(value.mode),
                    modified_rules_count: Ok(value.modified_rules_count),
                    name: Ok(value.name),
                    package_id: Ok(value.package_id),
                    rules_count: Ok(value.rules_count),
                }
            }
        }

    ///Defines an identifier of a schema.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines an identifier of a schema.",
    ///  "readOnly": true,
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
    pub struct WafManagedRulesSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for WafManagedRulesSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WafManagedRulesSchemasIdentifier> for ::std::string::String {
        fn from(value: WafManagedRulesSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WafManagedRulesSchemasIdentifier {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafManagedRulesSchemasIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafManagedRulesSchemasIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafManagedRulesSchemasIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WafManagedRulesSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waf::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesTraditionalAllowRule {
            allowed_modes: ::std::result::Result<
                super::WafManagedRulesAllowedModesAllowTraditional,
                ::std::string::String,
            >,
            default_mode: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            description: ::std::result::Result<
                super::WafManagedRulesSchemasDescription,
                ::std::string::String,
            >,
            group: ::std::result::Result<
                super::WafManagedRulesTraditionalAllowRuleGroup,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                super::WafManagedRulesRuleComponentsSchemasIdentifier,
                ::std::string::String,
            >,
            mode: ::std::result::Result<
                super::WafManagedRulesModeAllowTraditional,
                ::std::string::String,
            >,
            package_id:
                ::std::result::Result<super::WafManagedRulesIdentifier, ::std::string::String>,
            priority: ::std::result::Result<super::WafManagedRulesPriority, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesTraditionalAllowRule {
            fn default() -> Self {
                Self {
                    allowed_modes: Err("no value supplied for allowed_modes".to_string()),
                    default_mode: Err("no value supplied for default_mode".to_string()),
                    description: Err("no value supplied for description".to_string()),
                    group: Err("no value supplied for group".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    mode: Err("no value supplied for mode".to_string()),
                    package_id: Err("no value supplied for package_id".to_string()),
                    priority: Err("no value supplied for priority".to_string()),
                }
            }
        }

        impl WafManagedRulesTraditionalAllowRule {
            pub fn allowed_modes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesAllowedModesAllowTraditional>,
                T::Error: ::std::fmt::Display,
            {
                self.allowed_modes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allowed_modes: {e}"));
                self
            }
            pub fn default_mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.default_mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for default_mode: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesSchemasDescription>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn group<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesTraditionalAllowRuleGroup>,
                T::Error: ::std::fmt::Display,
            {
                self.group = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for group: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesRuleComponentsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesModeAllowTraditional>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
            pub fn package_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.package_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for package_id: {e}"));
                self
            }
            pub fn priority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesPriority>,
                T::Error: ::std::fmt::Display,
            {
                self.priority = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for priority: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesTraditionalAllowRule>
            for super::WafManagedRulesTraditionalAllowRule
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesTraditionalAllowRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allowed_modes: value.allowed_modes?,
                    default_mode: value.default_mode?,
                    description: value.description?,
                    group: value.group?,
                    id: value.id?,
                    mode: value.mode?,
                    package_id: value.package_id?,
                    priority: value.priority?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesTraditionalAllowRule>
            for WafManagedRulesTraditionalAllowRule
        {
            fn from(value: super::WafManagedRulesTraditionalAllowRule) -> Self {
                Self {
                    allowed_modes: Ok(value.allowed_modes),
                    default_mode: Ok(value.default_mode),
                    description: Ok(value.description),
                    group: Ok(value.group),
                    id: Ok(value.id),
                    mode: Ok(value.mode),
                    package_id: Ok(value.package_id),
                    priority: Ok(value.priority),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesTraditionalAllowRuleGroup {
            id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafManagedRulesTraditionalAllowRuleGroup {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl WafManagedRulesTraditionalAllowRuleGroup {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesTraditionalAllowRuleGroup>
            for super::WafManagedRulesTraditionalAllowRuleGroup
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesTraditionalAllowRuleGroup,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesTraditionalAllowRuleGroup>
            for WafManagedRulesTraditionalAllowRuleGroup
        {
            fn from(value: super::WafManagedRulesTraditionalAllowRuleGroup) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesTraditionalDenyRule {
            allowed_modes: ::std::result::Result<
                super::WafManagedRulesAllowedModesDenyTraditional,
                ::std::string::String,
            >,
            default_mode:
                ::std::result::Result<super::WafManagedRulesDefaultMode, ::std::string::String>,
            description: ::std::result::Result<
                super::WafManagedRulesSchemasDescription,
                ::std::string::String,
            >,
            group: ::std::result::Result<
                super::WafManagedRulesTraditionalDenyRuleGroup,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                super::WafManagedRulesRuleComponentsSchemasIdentifier,
                ::std::string::String,
            >,
            mode: ::std::result::Result<
                super::WafManagedRulesModeDenyTraditional,
                ::std::string::String,
            >,
            package_id:
                ::std::result::Result<super::WafManagedRulesIdentifier, ::std::string::String>,
            priority: ::std::result::Result<super::WafManagedRulesPriority, ::std::string::String>,
        }

        impl ::std::default::Default for WafManagedRulesTraditionalDenyRule {
            fn default() -> Self {
                Self {
                    allowed_modes: Err("no value supplied for allowed_modes".to_string()),
                    default_mode: Err("no value supplied for default_mode".to_string()),
                    description: Err("no value supplied for description".to_string()),
                    group: Err("no value supplied for group".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    mode: Err("no value supplied for mode".to_string()),
                    package_id: Err("no value supplied for package_id".to_string()),
                    priority: Err("no value supplied for priority".to_string()),
                }
            }
        }

        impl WafManagedRulesTraditionalDenyRule {
            pub fn allowed_modes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesAllowedModesDenyTraditional>,
                T::Error: ::std::fmt::Display,
            {
                self.allowed_modes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allowed_modes: {e}"));
                self
            }
            pub fn default_mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesDefaultMode>,
                T::Error: ::std::fmt::Display,
            {
                self.default_mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for default_mode: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesSchemasDescription>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn group<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesTraditionalDenyRuleGroup>,
                T::Error: ::std::fmt::Display,
            {
                self.group = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for group: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesRuleComponentsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesModeDenyTraditional>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
            pub fn package_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.package_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for package_id: {e}"));
                self
            }
            pub fn priority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafManagedRulesPriority>,
                T::Error: ::std::fmt::Display,
            {
                self.priority = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for priority: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesTraditionalDenyRule>
            for super::WafManagedRulesTraditionalDenyRule
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesTraditionalDenyRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allowed_modes: value.allowed_modes?,
                    default_mode: value.default_mode?,
                    description: value.description?,
                    group: value.group?,
                    id: value.id?,
                    mode: value.mode?,
                    package_id: value.package_id?,
                    priority: value.priority?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesTraditionalDenyRule>
            for WafManagedRulesTraditionalDenyRule
        {
            fn from(value: super::WafManagedRulesTraditionalDenyRule) -> Self {
                Self {
                    allowed_modes: Ok(value.allowed_modes),
                    default_mode: Ok(value.default_mode),
                    description: Ok(value.description),
                    group: Ok(value.group),
                    id: Ok(value.id),
                    mode: Ok(value.mode),
                    package_id: Ok(value.package_id),
                    priority: Ok(value.priority),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafManagedRulesTraditionalDenyRuleGroup {
            id: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafManagedRulesTraditionalDenyRuleGroup {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl WafManagedRulesTraditionalDenyRuleGroup {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafManagedRulesComponentsSchemasIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafManagedRulesTraditionalDenyRuleGroup>
            for super::WafManagedRulesTraditionalDenyRuleGroup
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafManagedRulesTraditionalDenyRuleGroup,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::WafManagedRulesTraditionalDenyRuleGroup>
            for WafManagedRulesTraditionalDenyRuleGroup
        {
            fn from(value: super::WafManagedRulesTraditionalDenyRuleGroup) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafOverridesUpdateWafOverrideBody {
            id: ::std::result::Result<super::FirewallIdentifier, ::std::string::String>,
            rewrite_action:
                ::std::result::Result<super::FirewallRewriteAction, ::std::string::String>,
            rules: ::std::result::Result<super::FirewallRules, ::std::string::String>,
            urls: ::std::result::Result<super::FirewallUrls, ::std::string::String>,
        }

        impl ::std::default::Default for WafOverridesUpdateWafOverrideBody {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    rewrite_action: Err("no value supplied for rewrite_action".to_string()),
                    rules: Err("no value supplied for rules".to_string()),
                    urls: Err("no value supplied for urls".to_string()),
                }
            }
        }

        impl WafOverridesUpdateWafOverrideBody {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn rewrite_action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallRewriteAction>,
                T::Error: ::std::fmt::Display,
            {
                self.rewrite_action = value.try_into().map_err(|e| {
                    format!("error converting supplied value for rewrite_action: {e}")
                });
                self
            }
            pub fn rules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallRules>,
                T::Error: ::std::fmt::Display,
            {
                self.rules = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for rules: {e}"));
                self
            }
            pub fn urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallUrls>,
                T::Error: ::std::fmt::Display,
            {
                self.urls = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for urls: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafOverridesUpdateWafOverrideBody>
            for super::WafOverridesUpdateWafOverrideBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafOverridesUpdateWafOverrideBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    rewrite_action: value.rewrite_action?,
                    rules: value.rules?,
                    urls: value.urls?,
                })
            }
        }

        impl ::std::convert::From<super::WafOverridesUpdateWafOverrideBody>
            for WafOverridesUpdateWafOverrideBody
        {
            fn from(value: super::WafOverridesUpdateWafOverrideBody) -> Self {
                Self {
                    id: Ok(value.id),
                    rewrite_action: Ok(value.rewrite_action),
                    rules: Ok(value.rules),
                    urls: Ok(value.urls),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafPackagesUpdateAWafPackageBody {
            action_mode: ::std::result::Result<
                ::std::option::Option<super::FirewallActionMode>,
                ::std::string::String,
            >,
            sensitivity: ::std::result::Result<
                ::std::option::Option<super::FirewallSensitivity>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafPackagesUpdateAWafPackageBody {
            fn default() -> Self {
                Self {
                    action_mode: Ok(Default::default()),
                    sensitivity: Ok(Default::default()),
                }
            }
        }

        impl WafPackagesUpdateAWafPackageBody {
            pub fn action_mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FirewallActionMode>>,
                T::Error: ::std::fmt::Display,
            {
                self.action_mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action_mode: {e}"));
                self
            }
            pub fn sensitivity<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FirewallSensitivity>>,
                T::Error: ::std::fmt::Display,
            {
                self.sensitivity = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for sensitivity: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafPackagesUpdateAWafPackageBody>
            for super::WafPackagesUpdateAWafPackageBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafPackagesUpdateAWafPackageBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action_mode: value.action_mode?,
                    sensitivity: value.sensitivity?,
                })
            }
        }

        impl ::std::convert::From<super::WafPackagesUpdateAWafPackageBody>
            for WafPackagesUpdateAWafPackageBody
        {
            fn from(value: super::WafPackagesUpdateAWafPackageBody) -> Self {
                Self {
                    action_mode: Ok(value.action_mode),
                    sensitivity: Ok(value.sensitivity),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleApiResponseCollection {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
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
                    ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleApiResponseCollection>
            for super::WafProductApiBundleApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleApiResponseCollection>
            for WafProductApiBundleApiResponseCollection
        {
            fn from(value: super::WafProductApiBundleApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleApiResponseCommon {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafProductApiBundleApiResponseCommonResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleApiResponseCommonResult>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleApiResponseCommon>
            for super::WafProductApiBundleApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleApiResponseCommon>
            for WafProductApiBundleApiResponseCommon
        {
            fn from(value: super::WafProductApiBundleApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::WafProductApiBundleApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::WafProductApiBundleApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleApiResponseCommonFailure>
            for super::WafProductApiBundleApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleApiResponseCommonFailure>
            for WafProductApiBundleApiResponseCommonFailure
        {
            fn from(value: super::WafProductApiBundleApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl WafProductApiBundleApiResponseCommonFailureErrorsItem {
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

        impl ::std::convert::TryFrom<WafProductApiBundleApiResponseCommonFailureErrorsItem>
            for super::WafProductApiBundleApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleApiResponseCommonFailureErrorsItem>
            for WafProductApiBundleApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::WafProductApiBundleApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///`WafProductApiBundleApiResponseCommonResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object"
    ///      }
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafProductApiBundleApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleApiResponseSingle {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafProductApiBundleApiResponseSingleResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleApiResponseSingleResult>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleApiResponseSingle>
            for super::WafProductApiBundleApiResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleApiResponseSingle>
            for WafProductApiBundleApiResponseSingle
        {
            fn from(value: super::WafProductApiBundleApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`WafProductApiBundleApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "allOf": [
    ///        {
    ///          "anyOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object"
    ///              }
    ///            },
    ///            {
    ///              "type": "string"
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "object",
    ///            "null"
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "type": [
    ///              "string",
    ///              "null"
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "anyOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object"
    ///              }
    ///            },
    ///            {
    ///              "type": "string"
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "type": [
    ///              "object",
    ///              "null"
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafProductApiBundleApiResponseSingleResult {
        Variant0(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Variant1(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleCustomDetection {
            id: ::std::result::Result<
                ::std::option::Option<super::WafProductApiBundleDetectionId>,
                ::std::string::String,
            >,
            password: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            username: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafProductApiBundleCustomDetection {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    password: Ok(Default::default()),
                    username: Ok(Default::default()),
                }
            }
        }

        impl WafProductApiBundleCustomDetection {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafProductApiBundleDetectionId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn password<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.password = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for password: {e}"));
                self
            }
            pub fn username<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.username = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for username: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafProductApiBundleCustomDetection>
            for super::WafProductApiBundleCustomDetection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleCustomDetection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    password: value.password?,
                    username: value.username?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleCustomDetection>
            for WafProductApiBundleCustomDetection
        {
            fn from(value: super::WafProductApiBundleCustomDetection) -> Self {
                Self {
                    id: Ok(value.id),
                    password: Ok(value.password),
                    username: Ok(value.username),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleCustomScan {
            id: ::std::result::Result<
                ::std::option::Option<super::WafProductApiBundleCustomScanId>,
                ::std::string::String,
            >,
            payload: ::std::result::Result<
                ::std::option::Option<super::WafProductApiBundleCustomScanPayload>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafProductApiBundleCustomScan {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    payload: Ok(Default::default()),
                }
            }
        }

        impl WafProductApiBundleCustomScan {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafProductApiBundleCustomScanId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn payload<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafProductApiBundleCustomScanPayload>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.payload = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for payload: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafProductApiBundleCustomScan>
            for super::WafProductApiBundleCustomScan
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleCustomScan,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    payload: value.payload?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleCustomScan> for WafProductApiBundleCustomScan {
            fn from(value: super::WafProductApiBundleCustomScan) -> Self {
                Self {
                    id: Ok(value.id),
                    payload: Ok(value.payload),
                }
            }
        }

    ///defines the unique ID for this custom scan expression.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "defines the unique ID for this custom scan
    /// expression.",
    ///  "examples": [
    ///    "a350a054caa840c9becd89c3b4f0195b"
    ///  ],
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/waf-product-api-bundle_identifier"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafProductApiBundleCustomScanId(pub WafProductApiBundleIdentifier);

    impl ::std::ops::Deref for WafProductApiBundleCustomScanId {
        type Target = WafProductApiBundleIdentifier;
        fn deref(&self) -> &WafProductApiBundleIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleCustomScanId> for WafProductApiBundleIdentifier {
        fn from(value: WafProductApiBundleCustomScanId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleIdentifier> for WafProductApiBundleCustomScanId {
        fn from(value: WafProductApiBundleIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WafProductApiBundleCustomScanId {
        type Err = <WafProductApiBundleIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafProductApiBundleCustomScanId {
        type Error = <WafProductApiBundleIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WafProductApiBundleCustomScanId {
        type Error = <WafProductApiBundleIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WafProductApiBundleCustomScanId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Defines the unique ID for this custom detection.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the unique ID for this custom detection.",
    ///  "examples": [
    ///    "18a14bafaa8eb1df04ce683ec18c765e"
    ///  ],
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/waf-product-api-bundle_identifier"
    ///    }
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafProductApiBundleDetectionId(pub WafProductApiBundleIdentifier);

    impl ::std::ops::Deref for WafProductApiBundleDetectionId {
        type Target = WafProductApiBundleIdentifier;
        fn deref(&self) -> &WafProductApiBundleIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleDetectionId> for WafProductApiBundleIdentifier {
        fn from(value: WafProductApiBundleDetectionId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleIdentifier> for WafProductApiBundleDetectionId {
        fn from(value: WafProductApiBundleIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WafProductApiBundleDetectionId {
        type Err = <WafProductApiBundleIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafProductApiBundleDetectionId {
        type Error = <WafProductApiBundleIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WafProductApiBundleDetectionId {
        type Error = <WafProductApiBundleIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WafProductApiBundleDetectionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Defines an identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines an identifier.",
    ///  "readOnly": true,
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
    pub struct WafProductApiBundleIdentifier(::std::string::String);

    impl ::std::ops::Deref for WafProductApiBundleIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleIdentifier> for ::std::string::String {
        fn from(value: WafProductApiBundleIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WafProductApiBundleIdentifier {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafProductApiBundleIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafProductApiBundleIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafProductApiBundleIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WafProductApiBundleIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waf::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`WafProductApiBundleMessages`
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
    ///      "message": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WafProductApiBundleMessages(pub ::std::vec::Vec<WafProductApiBundleMessagesItem>);

    impl ::std::ops::Deref for WafProductApiBundleMessages {
        type Target = ::std::vec::Vec<WafProductApiBundleMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<WafProductApiBundleMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleMessages>
        for ::std::vec::Vec<WafProductApiBundleMessagesItem>
    {
        fn from(value: WafProductApiBundleMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<WafProductApiBundleMessagesItem>>
        for WafProductApiBundleMessages
    {
        fn from(value: ::std::vec::Vec<WafProductApiBundleMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl WafProductApiBundleMessagesItem {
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

        impl ::std::convert::TryFrom<WafProductApiBundleMessagesItem>
            for super::WafProductApiBundleMessagesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleMessagesItem>
            for WafProductApiBundleMessagesItem
        {
            fn from(value: super::WafProductApiBundleMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleResponseCustomDetection {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafProductApiBundleCustomDetection,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleResponseCustomDetection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleResponseCustomDetection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleCustomDetection>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleResponseCustomDetection>
            for super::WafProductApiBundleResponseCustomDetection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleResponseCustomDetection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleResponseCustomDetection>
            for WafProductApiBundleResponseCustomDetection
        {
            fn from(value: super::WafProductApiBundleResponseCustomDetection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleResponseCustomDetectionCollection {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::WafProductApiBundleCustomDetection>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleResponseCustomDetectionCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleResponseCustomDetectionCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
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
                    ::std::vec::Vec<super::WafProductApiBundleCustomDetection>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleResponseCustomDetectionCollection>
            for super::WafProductApiBundleResponseCustomDetectionCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleResponseCustomDetectionCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleResponseCustomDetectionCollection>
            for WafProductApiBundleResponseCustomDetectionCollection
        {
            fn from(value: super::WafProductApiBundleResponseCustomDetectionCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleResponseCustomScanCollection {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::WafProductApiBundleCustomScan>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleResponseCustomScanCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleResponseCustomScanCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::WafProductApiBundleCustomScan>>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleResponseCustomScanCollection>
            for super::WafProductApiBundleResponseCustomScanCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleResponseCustomScanCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleResponseCustomScanCollection>
            for WafProductApiBundleResponseCustomScanCollection
        {
            fn from(value: super::WafProductApiBundleResponseCustomScanCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleResponseStatus {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<super::WafProductApiBundleStatus, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleResponseStatus {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleResponseStatus {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleStatus>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleResponseStatus>
            for super::WafProductApiBundleResponseStatus
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleResponseStatus,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleResponseStatus>
            for WafProductApiBundleResponseStatus
        {
            fn from(value: super::WafProductApiBundleResponseStatus) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleSchemasApiResponseCollection {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafProductApiBundleSchemasApiResponseCollectionResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleSchemasApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleSchemasApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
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
                    super::WafProductApiBundleSchemasApiResponseCollectionResult,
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

        impl ::std::convert::TryFrom<WafProductApiBundleSchemasApiResponseCollection>
            for super::WafProductApiBundleSchemasApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleSchemasApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleSchemasApiResponseCollection>
            for WafProductApiBundleSchemasApiResponseCollection
        {
            fn from(value: super::WafProductApiBundleSchemasApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`WafProductApiBundleSchemasApiResponseCollectionResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object"
    ///      }
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "object"
    ///          }
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "type": "object"
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "type": "array",
    ///            "items": {
    ///              "type": "object"
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafProductApiBundleSchemasApiResponseCollectionResult {
        Variant0(::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>),
        Variant1,
    }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleSchemasApiResponseCommon {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafProductApiBundleSchemasApiResponseCommonResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleSchemasApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleSchemasApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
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
                    super::WafProductApiBundleSchemasApiResponseCommonResult,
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

        impl ::std::convert::TryFrom<WafProductApiBundleSchemasApiResponseCommon>
            for super::WafProductApiBundleSchemasApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleSchemasApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleSchemasApiResponseCommon>
            for WafProductApiBundleSchemasApiResponseCommon
        {
            fn from(value: super::WafProductApiBundleSchemasApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleSchemasApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<
                    super::WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem,
                >,
                ::std::string::String,
            >,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleSchemasApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleSchemasApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem,
                    >,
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
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleSchemasApiResponseCommonFailure>
            for super::WafProductApiBundleSchemasApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleSchemasApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleSchemasApiResponseCommonFailure>
            for WafProductApiBundleSchemasApiResponseCommonFailure
        {
            fn from(value: super::WafProductApiBundleSchemasApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem {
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

        impl ::std::convert::TryFrom<WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem>
            for super::WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleSchemasApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

    ///`WafProductApiBundleSchemasApiResponseCommonResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object"
    ///      }
    ///    },
    ///    {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafProductApiBundleSchemasApiResponseCommonResult {
        Variant0(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Variant1(::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>),
        Variant2(::std::option::Option<::std::string::String>),
    }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleSchemasApiResponseSingle {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafProductApiBundleSchemasApiResponseSingleResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleSchemasApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleSchemasApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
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
                    super::WafProductApiBundleSchemasApiResponseSingleResult,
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

        impl ::std::convert::TryFrom<WafProductApiBundleSchemasApiResponseSingle>
            for super::WafProductApiBundleSchemasApiResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleSchemasApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleSchemasApiResponseSingle>
            for WafProductApiBundleSchemasApiResponseSingle
        {
            fn from(value: super::WafProductApiBundleSchemasApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`WafProductApiBundleSchemasApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "allOf": [
    ///        {
    ///          "anyOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object"
    ///              }
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "object",
    ///            "null"
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "type": [
    ///              "string",
    ///              "null"
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "anyOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object"
    ///              }
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "type": [
    ///              "object",
    ///              "null"
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafProductApiBundleSchemasApiResponseSingleResult {
        Variant0(WafProductApiBundleSchemasApiResponseSingleResultVariant0),
        Variant1(::std::option::Option<::std::string::String>),
    }

    impl ::std::convert::From<WafProductApiBundleSchemasApiResponseSingleResultVariant0>
        for WafProductApiBundleSchemasApiResponseSingleResult
    {
        fn from(value: WafProductApiBundleSchemasApiResponseSingleResultVariant0) -> Self {
            Self::Variant0(value)
        }
    }

    ///`WafProductApiBundleSchemasApiResponseSingleResultVariant0`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "anyOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object"
    ///          }
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ]
    ///    },
    ///    {
    ///      "not": {
    ///        "type": [
    ///          "string",
    ///          "null"
    ///        ]
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WafProductApiBundleSchemasApiResponseSingleResultVariant0 {
        Variant0(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Variant1,
    }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleSchemasResponseStatus {
            errors:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            messages:
                ::std::result::Result<super::WafProductApiBundleMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::WafProductApiBundleSchemasStatus,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleSchemasResponseStatus {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WafProductApiBundleSchemasResponseStatus {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WafProductApiBundleSchemasStatus>,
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

        impl ::std::convert::TryFrom<WafProductApiBundleSchemasResponseStatus>
            for super::WafProductApiBundleSchemasResponseStatus
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleSchemasResponseStatus,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleSchemasResponseStatus>
            for WafProductApiBundleSchemasResponseStatus
        {
            fn from(value: super::WafProductApiBundleSchemasResponseStatus) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleSchemasStatus {
            modified: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafProductApiBundleSchemasStatus {
            fn default() -> Self {
                Self {
                    modified: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl WafProductApiBundleSchemasStatus {
            pub fn modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafProductApiBundleSchemasStatus>
            for super::WafProductApiBundleSchemasStatus
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleSchemasStatus,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    modified: value.modified?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleSchemasStatus>
            for WafProductApiBundleSchemasStatus
        {
            fn from(value: super::WafProductApiBundleSchemasStatus) -> Self {
                Self {
                    modified: Ok(value.modified),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WafProductApiBundleStatus {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for WafProductApiBundleStatus {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl WafProductApiBundleStatus {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafProductApiBundleStatus> for super::WafProductApiBundleStatus {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafProductApiBundleStatus,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::WafProductApiBundleStatus> for WafProductApiBundleStatus {
            fn from(value: super::WafProductApiBundleStatus) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum WafRuleGroupsListWafRuleGroupsDirection {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for WafRuleGroupsListWafRuleGroupsDirection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for WafRuleGroupsListWafRuleGroupsDirection {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WafRuleGroupsListWafRuleGroupsDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafRuleGroupsListWafRuleGroupsDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafRuleGroupsListWafRuleGroupsDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafRuleGroupsUpdateAWafRuleGroupBody {
            mode: ::std::result::Result<
                ::std::option::Option<super::WafManagedRulesMode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafRuleGroupsUpdateAWafRuleGroupBody {
            fn default() -> Self {
                Self {
                    mode: Ok(Default::default()),
                }
            }
        }

        impl WafRuleGroupsUpdateAWafRuleGroupBody {
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WafManagedRulesMode>>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafRuleGroupsUpdateAWafRuleGroupBody>
            for super::WafRuleGroupsUpdateAWafRuleGroupBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafRuleGroupsUpdateAWafRuleGroupBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { mode: value.mode? })
            }
        }

        impl ::std::convert::From<super::WafRuleGroupsUpdateAWafRuleGroupBody>
            for WafRuleGroupsUpdateAWafRuleGroupBody
        {
            fn from(value: super::WafRuleGroupsUpdateAWafRuleGroupBody) -> Self {
                Self {
                    mode: Ok(value.mode),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum WafRulesListWafRulesDirection {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for WafRulesListWafRulesDirection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for WafRulesListWafRulesDirection {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WafRulesListWafRulesDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafRulesListWafRulesDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafRulesListWafRulesDirection {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct WafRulesUpdateAWafRuleBody {
            mode: ::std::result::Result<
                ::std::option::Option<super::WafRulesUpdateAWafRuleBodyMode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WafRulesUpdateAWafRuleBody {
            fn default() -> Self {
                Self {
                    mode: Ok(Default::default()),
                }
            }
        }

        impl WafRulesUpdateAWafRuleBody {
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WafRulesUpdateAWafRuleBodyMode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WafRulesUpdateAWafRuleBody> for super::WafRulesUpdateAWafRuleBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WafRulesUpdateAWafRuleBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { mode: value.mode? })
            }
        }

        impl ::std::convert::From<super::WafRulesUpdateAWafRuleBody> for WafRulesUpdateAWafRuleBody {
            fn from(value: super::WafRulesUpdateAWafRuleBody) -> Self {
                Self {
                    mode: Ok(value.mode),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum WafRulesUpdateAWafRuleBodyMode {
        #[serde(rename = "default")]
        Default,
        #[serde(rename = "disable")]
        Disable,
        #[serde(rename = "simulate")]
        Simulate,
        #[serde(rename = "block")]
        Block,
        #[serde(rename = "challenge")]
        Challenge,
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for WafRulesUpdateAWafRuleBodyMode {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Default => f.write_str("default"),
                Self::Disable => f.write_str("disable"),
                Self::Simulate => f.write_str("simulate"),
                Self::Block => f.write_str("block"),
                Self::Challenge => f.write_str("challenge"),
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for WafRulesUpdateAWafRuleBodyMode {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            match value {
                "default" => Ok(Self::Default),
                "disable" => Ok(Self::Disable),
                "simulate" => Ok(Self::Simulate),
                "block" => Ok(Self::Block),
                "challenge" => Ok(Self::Challenge),
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WafRulesUpdateAWafRuleBodyMode {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafRulesUpdateAWafRuleBodyMode {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafRulesUpdateAWafRuleBodyMode {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }
