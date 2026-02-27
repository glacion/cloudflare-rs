use crate::user::types::*;

        #[derive(Clone, Debug)]
        pub struct UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody {
            configuration:
                ::std::result::Result<super::FirewallUaConfiguration, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::FirewallDescription>,
                ::std::string::String,
            >,
            mode: ::std::result::Result<super::FirewallSchemasMode, ::std::string::String>,
            paused: ::std::result::Result<
                ::std::option::Option<super::FirewallSchemasPaused>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody {
            fn default() -> Self {
                Self {
                    configuration: Err("no value supplied for configuration".to_string()),
                    description: Ok(Default::default()),
                    mode: Err("no value supplied for mode".to_string()),
                    paused: Ok(Default::default()),
                }
            }
        }

        impl UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody {
            pub fn configuration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallUaConfiguration>,
                T::Error: ::std::fmt::Display,
            {
                self.configuration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for configuration: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FirewallDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallSchemasMode>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
            pub fn paused<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FirewallSchemasPaused>>,
                T::Error: ::std::fmt::Display,
            {
                self.paused = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for paused: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody>
            for super::UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    configuration: value.configuration?,
                    description: value.description?,
                    mode: value.mode?,
                    paused: value.paused?,
                })
            }
        }

        impl ::std::convert::From<super::UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody>
            for UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody
        {
            fn from(value: super::UserAgentBlockingRulesCreateAUserAgentBlockingRuleBody) -> Self {
                Self {
                    configuration: Ok(value.configuration),
                    description: Ok(value.description),
                    mode: Ok(value.mode),
                    paused: Ok(value.paused),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody {
            configuration:
                ::std::result::Result<super::FirewallConfiguration, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::FirewallDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                super::FirewallComponentsSchemasIdentifier,
                ::std::string::String,
            >,
            mode: ::std::result::Result<super::FirewallSchemasMode, ::std::string::String>,
            paused: ::std::result::Result<
                ::std::option::Option<super::FirewallSchemasPaused>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody {
            fn default() -> Self {
                Self {
                    configuration: Err("no value supplied for configuration".to_string()),
                    description: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    mode: Err("no value supplied for mode".to_string()),
                    paused: Ok(Default::default()),
                }
            }
        }

        impl UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody {
            pub fn configuration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallConfiguration>,
                T::Error: ::std::fmt::Display,
            {
                self.configuration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for configuration: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FirewallDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallComponentsSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FirewallSchemasMode>,
                T::Error: ::std::fmt::Display,
            {
                self.mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mode: {e}"));
                self
            }
            pub fn paused<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FirewallSchemasPaused>>,
                T::Error: ::std::fmt::Display,
            {
                self.paused = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for paused: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody>
            for super::UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    configuration: value.configuration?,
                    description: value.description?,
                    id: value.id?,
                    mode: value.mode?,
                    paused: value.paused?,
                })
            }
        }

        impl ::std::convert::From<super::UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody>
            for UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody
        {
            fn from(value: super::UserAgentBlockingRulesUpdateAUserAgentBlockingRuleBody) -> Self {
                Self {
                    configuration: Ok(value.configuration),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    mode: Ok(value.mode),
                    paused: Ok(value.paused),
                }
            }
        }

    ///The billing item action.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The billing item action.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "subscription"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 30
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct UserBillingHistoryDeprecatedBillingHistoryDetailsAction(::std::string::String);

    impl ::std::ops::Deref for UserBillingHistoryDeprecatedBillingHistoryDetailsAction {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<UserBillingHistoryDeprecatedBillingHistoryDetailsAction>
        for ::std::string::String
    {
        fn from(value: UserBillingHistoryDeprecatedBillingHistoryDetailsAction) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for UserBillingHistoryDeprecatedBillingHistoryDetailsAction {
        type Err = crate::user::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            if value.chars().count() > 30usize {
                return Err("longer than 30 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for UserBillingHistoryDeprecatedBillingHistoryDetailsAction {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for UserBillingHistoryDeprecatedBillingHistoryDetailsAction {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::user::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The billing item type.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The billing item type.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "charge"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 30
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct UserBillingHistoryDeprecatedBillingHistoryDetailsType(::std::string::String);

    impl ::std::ops::Deref for UserBillingHistoryDeprecatedBillingHistoryDetailsType {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<UserBillingHistoryDeprecatedBillingHistoryDetailsType>
        for ::std::string::String
    {
        fn from(value: UserBillingHistoryDeprecatedBillingHistoryDetailsType) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for UserBillingHistoryDeprecatedBillingHistoryDetailsType {
        type Err = crate::user::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            if value.chars().count() > 30usize {
                return Err("longer than 30 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for UserBillingHistoryDeprecatedBillingHistoryDetailsType {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for UserBillingHistoryDeprecatedBillingHistoryDetailsType {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::user::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct UserGroupPoliciesItem {
            access: ::std::result::Result<super::IamAccess, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            permission_groups:
                ::std::result::Result<super::IamPermissionGroupIds, ::std::string::String>,
            resource_groups:
                ::std::result::Result<super::IamResourceGroupIds, ::std::string::String>,
        }

        impl ::std::default::Default for UserGroupPoliciesItem {
            fn default() -> Self {
                Self {
                    access: Err("no value supplied for access".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    permission_groups: Err("no value supplied for permission_groups".to_string()),
                    resource_groups: Err("no value supplied for resource_groups".to_string()),
                }
            }
        }

        impl UserGroupPoliciesItem {
            pub fn access<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::IamAccess>,
                T::Error: ::std::fmt::Display,
            {
                self.access = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for access: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn permission_groups<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::IamPermissionGroupIds>,
                T::Error: ::std::fmt::Display,
            {
                self.permission_groups = value.try_into().map_err(|e| {
                    format!("error converting supplied value for permission_groups: {e}")
                });
                self
            }
            pub fn resource_groups<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::IamResourceGroupIds>,
                T::Error: ::std::fmt::Display,
            {
                self.resource_groups = value.try_into().map_err(|e| {
                    format!("error converting supplied value for resource_groups: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<UserGroupPoliciesItem> for super::UserGroupPoliciesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserGroupPoliciesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    access: value.access?,
                    id: value.id?,
                    permission_groups: value.permission_groups?,
                    resource_groups: value.resource_groups?,
                })
            }
        }

        impl ::std::convert::From<super::UserGroupPoliciesItem> for UserGroupPoliciesItem {
            fn from(value: super::UserGroupPoliciesItem) -> Self {
                Self {
                    access: Ok(value.access),
                    id: Ok(value.id),
                    permission_groups: Ok(value.permission_groups),
                    resource_groups: Ok(value.resource_groups),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum UserSAccountMembershipsUpdateMembershipBodyStatus {
        #[serde(rename = "accepted")]
        Accepted,
        #[serde(rename = "rejected")]
        Rejected,
    }

    impl ::std::fmt::Display for UserSAccountMembershipsUpdateMembershipBodyStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Accepted => f.write_str("accepted"),
                Self::Rejected => f.write_str("rejected"),
            }
        }
    }

    impl ::std::str::FromStr for UserSAccountMembershipsUpdateMembershipBodyStatus {
        type Err = crate::user::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            match value {
                "accepted" => Ok(Self::Accepted),
                "rejected" => Ok(Self::Rejected),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UserSAccountMembershipsUpdateMembershipBodyStatus {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
    pub enum UserSInvitesRespondToInvitationBodyStatus {
        #[serde(rename = "accepted")]
        Accepted,
        #[serde(rename = "rejected")]
        Rejected,
    }

    impl ::std::fmt::Display for UserSInvitesRespondToInvitationBodyStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Accepted => f.write_str("accepted"),
                Self::Rejected => f.write_str("rejected"),
            }
        }
    }

    impl ::std::str::FromStr for UserSInvitesRespondToInvitationBodyStatus {
        type Err = crate::user::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            match value {
                "accepted" => Ok(Self::Accepted),
                "rejected" => Ok(Self::Rejected),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UserSInvitesRespondToInvitationBodyStatus {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UserSInvitesRespondToInvitationBodyStatus {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UserSInvitesRespondToInvitationBodyStatus {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    ///An expression that selects the user ID used in the credentials check.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Username Expression",
    ///  "description": "An expression that selects the user ID used in the
    /// credentials check.",
    ///  "examples": [
    ///    "url_decode(http.request.body.form[\\\"username\\\"][0])"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct UsernameExpression(::std::string::String);

    impl ::std::ops::Deref for UsernameExpression {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<UsernameExpression> for ::std::string::String {
        fn from(value: UsernameExpression) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for UsernameExpression {
        type Err = crate::user::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for UsernameExpression {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UsernameExpression {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UsernameExpression {
        type Error = crate::user::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::user::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for UsernameExpression {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::user::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
