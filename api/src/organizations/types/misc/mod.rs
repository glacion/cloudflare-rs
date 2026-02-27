use crate::organizations::types::*;

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiAccount {
            created_on: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            settings: ::std::result::Result<
                super::OrganizationsApiAccountSettings,
                ::std::string::String,
            >,
            type_: ::std::result::Result<super::OrganizationsApiAccountType, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiAccount {
            fn default() -> Self {
                Self {
                    created_on: Err("no value supplied for created_on".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    settings: Err("no value supplied for settings".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl OrganizationsApiAccount {
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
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
            pub fn settings<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiAccountSettings>,
                T::Error: ::std::fmt::Display,
            {
                self.settings = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for settings: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiAccountType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiAccount> for super::OrganizationsApiAccount {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiAccount,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_on: value.created_on?,
                    id: value.id?,
                    name: value.name?,
                    settings: value.settings?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiAccount> for OrganizationsApiAccount {
            fn from(value: super::OrganizationsApiAccount) -> Self {
                Self {
                    created_on: Ok(value.created_on),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    settings: Ok(value.settings),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiAccountSettings {
            abuse_contact_email: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            access_approval_expiry: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            api_access_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            default_nameservers: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            enforce_twofactor:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            use_account_custom_ns_by_default:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiAccountSettings {
            fn default() -> Self {
                Self {
                    abuse_contact_email: Err(
                        "no value supplied for abuse_contact_email".to_string()
                    ),
                    access_approval_expiry: Err(
                        "no value supplied for access_approval_expiry".to_string()
                    ),
                    api_access_enabled: Err("no value supplied for api_access_enabled".to_string()),
                    default_nameservers: Err(
                        "no value supplied for default_nameservers".to_string()
                    ),
                    enforce_twofactor: Err("no value supplied for enforce_twofactor".to_string()),
                    use_account_custom_ns_by_default: Err(
                        "no value supplied for use_account_custom_ns_by_default".to_string(),
                    ),
                }
            }
        }

        impl OrganizationsApiAccountSettings {
            pub fn abuse_contact_email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.abuse_contact_email = value.try_into().map_err(|e| {
                    format!("error converting supplied value for abuse_contact_email: {e}")
                });
                self
            }
            pub fn access_approval_expiry<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.access_approval_expiry = value.try_into().map_err(|e| {
                    format!("error converting supplied value for access_approval_expiry: {e}")
                });
                self
            }
            pub fn api_access_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.api_access_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for api_access_enabled: {e}")
                });
                self
            }
            pub fn default_nameservers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.default_nameservers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for default_nameservers: {e}")
                });
                self
            }
            pub fn enforce_twofactor<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enforce_twofactor = value.try_into().map_err(|e| {
                    format!("error converting supplied value for enforce_twofactor: {e}")
                });
                self
            }
            pub fn use_account_custom_ns_by_default<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.use_account_custom_ns_by_default = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for use_account_custom_ns_by_default: {e}"
                    )
                });
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiAccountSettings>
            for super::OrganizationsApiAccountSettings
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiAccountSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    abuse_contact_email: value.abuse_contact_email?,
                    access_approval_expiry: value.access_approval_expiry?,
                    api_access_enabled: value.api_access_enabled?,
                    default_nameservers: value.default_nameservers?,
                    enforce_twofactor: value.enforce_twofactor?,
                    use_account_custom_ns_by_default: value.use_account_custom_ns_by_default?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiAccountSettings>
            for OrganizationsApiAccountSettings
        {
            fn from(value: super::OrganizationsApiAccountSettings) -> Self {
                Self {
                    abuse_contact_email: Ok(value.abuse_contact_email),
                    access_approval_expiry: Ok(value.access_approval_expiry),
                    api_access_enabled: Ok(value.api_access_enabled),
                    default_nameservers: Ok(value.default_nameservers),
                    enforce_twofactor: Ok(value.enforce_twofactor),
                    use_account_custom_ns_by_default: Ok(value.use_account_custom_ns_by_default),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum OrganizationsApiAccountType {
        #[serde(rename = "standard")]
        Standard,
        #[serde(rename = "enterprise")]
        Enterprise,
    }

    impl ::std::fmt::Display for OrganizationsApiAccountType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Standard => f.write_str("standard"),
                Self::Enterprise => f.write_str("enterprise"),
            }
        }
    }

    impl ::std::str::FromStr for OrganizationsApiAccountType {
        type Err = crate::organizations::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            match value {
                "standard" => Ok(Self::Standard),
                "enterprise" => Ok(Self::Enterprise),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for OrganizationsApiAccountType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiAccountType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiAccountType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiBatchAccountMoveResponse {
            statuses: ::std::result::Result<
                super::OrganizationsApiBatchAccountMoveResponseStatuses,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiBatchAccountMoveResponse {
            fn default() -> Self {
                Self {
                    statuses: Err("no value supplied for statuses".to_string()),
                }
            }
        }

        impl OrganizationsApiBatchAccountMoveResponse {
            pub fn statuses<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiBatchAccountMoveResponseStatuses>,
                T::Error: ::std::fmt::Display,
            {
                self.statuses = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for statuses: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiBatchAccountMoveResponse>
            for super::OrganizationsApiBatchAccountMoveResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiBatchAccountMoveResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    statuses: value.statuses?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiBatchAccountMoveResponse>
            for OrganizationsApiBatchAccountMoveResponse
        {
            fn from(value: super::OrganizationsApiBatchAccountMoveResponse) -> Self {
                Self {
                    statuses: Ok(value.statuses),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiBatchAccountMoveResponseStatuses {
            message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            moved: ::std::result::Result<bool, ::std::string::String>,
            tag: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiBatchAccountMoveResponseStatuses {
            fn default() -> Self {
                Self {
                    message: Ok(Default::default()),
                    moved: Err("no value supplied for moved".to_string()),
                    tag: Err("no value supplied for tag".to_string()),
                }
            }
        }

        impl OrganizationsApiBatchAccountMoveResponseStatuses {
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
            pub fn moved<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.moved = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for moved: {e}"));
                self
            }
            pub fn tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tag: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiBatchAccountMoveResponseStatuses>
            for super::OrganizationsApiBatchAccountMoveResponseStatuses
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiBatchAccountMoveResponseStatuses,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    message: value.message?,
                    moved: value.moved?,
                    tag: value.tag?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiBatchAccountMoveResponseStatuses>
            for OrganizationsApiBatchAccountMoveResponseStatuses
        {
            fn from(value: super::OrganizationsApiBatchAccountMoveResponseStatuses) -> Self {
                Self {
                    message: Ok(value.message),
                    moved: Ok(value.moved),
                    tag: Ok(value.tag),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiBatchCreateMembersRequest {
            members: ::std::result::Result<
                ::std::vec::Vec<super::OrganizationsApiCreateSingleMember>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiBatchCreateMembersRequest {
            fn default() -> Self {
                Self {
                    members: Err("no value supplied for members".to_string()),
                }
            }
        }

        impl OrganizationsApiBatchCreateMembersRequest {
            pub fn members<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::OrganizationsApiCreateSingleMember>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.members = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for members: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiBatchCreateMembersRequest>
            for super::OrganizationsApiBatchCreateMembersRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiBatchCreateMembersRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    members: value.members?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiBatchCreateMembersRequest>
            for OrganizationsApiBatchCreateMembersRequest
        {
            fn from(value: super::OrganizationsApiBatchCreateMembersRequest) -> Self {
                Self {
                    members: Ok(value.members),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiBoolAllocation {
            type_: ::std::result::Result<
                super::OrganizationsApiBoolAllocationType,
                ::std::string::String,
            >,
            value: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiBoolAllocation {
            fn default() -> Self {
                Self {
                    type_: Err("no value supplied for type_".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl OrganizationsApiBoolAllocation {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiBoolAllocationType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiBoolAllocation>
            for super::OrganizationsApiBoolAllocation
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiBoolAllocation,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiBoolAllocation>
            for OrganizationsApiBoolAllocation
        {
            fn from(value: super::OrganizationsApiBoolAllocation) -> Self {
                Self {
                    type_: Ok(value.type_),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum OrganizationsApiBoolAllocationType {
        #[serde(rename = "bool")]
        Bool,
    }

    impl ::std::fmt::Display for OrganizationsApiBoolAllocationType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Bool => f.write_str("bool"),
            }
        }
    }

    impl ::std::str::FromStr for OrganizationsApiBoolAllocationType {
        type Err = crate::organizations::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            match value {
                "bool" => Ok(Self::Bool),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for OrganizationsApiBoolAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiBoolAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiBoolAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiCreateMemberRequest {
            member: ::std::result::Result<
                super::OrganizationsApiCreateSingleMember,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiCreateMemberRequest {
            fn default() -> Self {
                Self {
                    member: Err("no value supplied for member".to_string()),
                }
            }
        }

        impl OrganizationsApiCreateMemberRequest {
            pub fn member<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiCreateSingleMember>,
                T::Error: ::std::fmt::Display,
            {
                self.member = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for member: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiCreateMemberRequest>
            for super::OrganizationsApiCreateMemberRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiCreateMemberRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    member: value.member?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiCreateMemberRequest>
            for OrganizationsApiCreateMemberRequest
        {
            fn from(value: super::OrganizationsApiCreateMemberRequest) -> Self {
                Self {
                    member: Ok(value.member),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiCreateSingleMember {
            status: ::std::result::Result<
                ::std::option::Option<super::OrganizationsApiCreateSingleMemberStatus>,
                ::std::string::String,
            >,
            user: ::std::result::Result<
                super::OrganizationsApiCreateSingleMemberUser,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiCreateSingleMember {
            fn default() -> Self {
                Self {
                    status: Ok(Default::default()),
                    user: Err("no value supplied for user".to_string()),
                }
            }
        }

        impl OrganizationsApiCreateSingleMember {
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::OrganizationsApiCreateSingleMemberStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn user<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiCreateSingleMemberUser>,
                T::Error: ::std::fmt::Display,
            {
                self.user = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for user: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiCreateSingleMember>
            for super::OrganizationsApiCreateSingleMember
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiCreateSingleMember,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    status: value.status?,
                    user: value.user?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiCreateSingleMember>
            for OrganizationsApiCreateSingleMember
        {
            fn from(value: super::OrganizationsApiCreateSingleMember) -> Self {
                Self {
                    status: Ok(value.status),
                    user: Ok(value.user),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum OrganizationsApiCreateSingleMemberStatus {
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "canceled")]
        Canceled,
    }

    impl ::std::fmt::Display for OrganizationsApiCreateSingleMemberStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Active => f.write_str("active"),
                Self::Canceled => f.write_str("canceled"),
            }
        }
    }

    impl ::std::str::FromStr for OrganizationsApiCreateSingleMemberStatus {
        type Err = crate::organizations::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            match value {
                "active" => Ok(Self::Active),
                "canceled" => Ok(Self::Canceled),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for OrganizationsApiCreateSingleMemberStatus {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiCreateSingleMemberStatus {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiCreateSingleMemberStatus {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiCreateSingleMemberUser {
            email: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiCreateSingleMemberUser {
            fn default() -> Self {
                Self {
                    email: Err("no value supplied for email".to_string()),
                }
            }
        }

        impl OrganizationsApiCreateSingleMemberUser {
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for email: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiCreateSingleMemberUser>
            for super::OrganizationsApiCreateSingleMemberUser
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiCreateSingleMemberUser,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    email: value.email?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiCreateSingleMemberUser>
            for OrganizationsApiCreateSingleMemberUser
        {
            fn from(value: super::OrganizationsApiCreateSingleMemberUser) -> Self {
                Self {
                    email: Ok(value.email),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiDeleteOrganizationResponse {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiDeleteOrganizationResponse {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl OrganizationsApiDeleteOrganizationResponse {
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
        }

        impl ::std::convert::TryFrom<OrganizationsApiDeleteOrganizationResponse>
            for super::OrganizationsApiDeleteOrganizationResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiDeleteOrganizationResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiDeleteOrganizationResponse>
            for OrganizationsApiDeleteOrganizationResponse
        {
            fn from(value: super::OrganizationsApiDeleteOrganizationResponse) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiEntitlement {
            allocation: ::std::result::Result<
                super::OrganizationsApiEntitlementAllocation,
                ::std::string::String,
            >,
            feature: ::std::result::Result<super::OrganizationsApiFeature, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiEntitlement {
            fn default() -> Self {
                Self {
                    allocation: Err("no value supplied for allocation".to_string()),
                    feature: Err("no value supplied for feature".to_string()),
                }
            }
        }

        impl OrganizationsApiEntitlement {
            pub fn allocation<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiEntitlementAllocation>,
                T::Error: ::std::fmt::Display,
            {
                self.allocation = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for allocation: {e}"));
                self
            }
            pub fn feature<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiFeature>,
                T::Error: ::std::fmt::Display,
            {
                self.feature = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for feature: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiEntitlement> for super::OrganizationsApiEntitlement {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiEntitlement,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allocation: value.allocation?,
                    feature: value.feature?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiEntitlement> for OrganizationsApiEntitlement {
            fn from(value: super::OrganizationsApiEntitlement) -> Self {
                Self {
                    allocation: Ok(value.allocation),
                    feature: Ok(value.feature),
                }
            }
        }

    ///`OrganizationsApiEntitlementAllocation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/organizations-api_MaxCountAllocation"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/organizations-api_BoolAllocation"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/organizations-api_NullAllocation"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum OrganizationsApiEntitlementAllocation {
        MaxCountAllocation(OrganizationsApiMaxCountAllocation),
        BoolAllocation(OrganizationsApiBoolAllocation),
        NullAllocation(OrganizationsApiNullAllocation),
    }

    impl ::std::convert::From<OrganizationsApiMaxCountAllocation>
        for OrganizationsApiEntitlementAllocation
    {
        fn from(value: OrganizationsApiMaxCountAllocation) -> Self {
            Self::MaxCountAllocation(value)
        }
    }

    impl ::std::convert::From<OrganizationsApiBoolAllocation>
        for OrganizationsApiEntitlementAllocation
    {
        fn from(value: OrganizationsApiBoolAllocation) -> Self {
            Self::BoolAllocation(value)
        }
    }

    impl ::std::convert::From<OrganizationsApiNullAllocation>
        for OrganizationsApiEntitlementAllocation
    {
        fn from(value: OrganizationsApiNullAllocation) -> Self {
            Self::NullAllocation(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiFeature {
            key: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiFeature {
            fn default() -> Self {
                Self {
                    key: Err("no value supplied for key".to_string()),
                }
            }
        }

        impl OrganizationsApiFeature {
            pub fn key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.key = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for key: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiFeature> for super::OrganizationsApiFeature {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiFeature,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { key: value.key? })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiFeature> for OrganizationsApiFeature {
            fn from(value: super::OrganizationsApiFeature) -> Self {
                Self { key: Ok(value.key) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiInnateEntitlements {
            allow_add_subdomain:
                ::std::result::Result<super::OrganizationsApiBoolAllocation, ::std::string::String>,
            allow_auto_accept_invites:
                ::std::result::Result<super::OrganizationsApiBoolAllocation, ::std::string::String>,
            cname_setup_allowed:
                ::std::result::Result<super::OrganizationsApiBoolAllocation, ::std::string::String>,
            custom_entitlements: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<super::OrganizationsApiEntitlement>>,
                ::std::string::String,
            >,
            mhs_certificate_count: ::std::result::Result<
                super::OrganizationsApiMaxCountAllocation,
                ::std::string::String,
            >,
            partial_setup_allowed:
                ::std::result::Result<super::OrganizationsApiBoolAllocation, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiInnateEntitlements {
            fn default() -> Self {
                Self {
                    allow_add_subdomain: Err(
                        "no value supplied for allow_add_subdomain".to_string()
                    ),
                    allow_auto_accept_invites: Err(
                        "no value supplied for allow_auto_accept_invites".to_string(),
                    ),
                    cname_setup_allowed: Err(
                        "no value supplied for cname_setup_allowed".to_string()
                    ),
                    custom_entitlements: Err(
                        "no value supplied for custom_entitlements".to_string()
                    ),
                    mhs_certificate_count: Err(
                        "no value supplied for mhs_certificate_count".to_string()
                    ),
                    partial_setup_allowed: Err(
                        "no value supplied for partial_setup_allowed".to_string()
                    ),
                }
            }
        }

        impl OrganizationsApiInnateEntitlements {
            pub fn allow_add_subdomain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiBoolAllocation>,
                T::Error: ::std::fmt::Display,
            {
                self.allow_add_subdomain = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_add_subdomain: {e}")
                });
                self
            }
            pub fn allow_auto_accept_invites<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiBoolAllocation>,
                T::Error: ::std::fmt::Display,
            {
                self.allow_auto_accept_invites = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_auto_accept_invites: {e}")
                });
                self
            }
            pub fn cname_setup_allowed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiBoolAllocation>,
                T::Error: ::std::fmt::Display,
            {
                self.cname_setup_allowed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cname_setup_allowed: {e}")
                });
                self
            }
            pub fn custom_entitlements<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<super::OrganizationsApiEntitlement>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_entitlements = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_entitlements: {e}")
                });
                self
            }
            pub fn mhs_certificate_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiMaxCountAllocation>,
                T::Error: ::std::fmt::Display,
            {
                self.mhs_certificate_count = value.try_into().map_err(|e| {
                    format!("error converting supplied value for mhs_certificate_count: {e}")
                });
                self
            }
            pub fn partial_setup_allowed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiBoolAllocation>,
                T::Error: ::std::fmt::Display,
            {
                self.partial_setup_allowed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for partial_setup_allowed: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiInnateEntitlements>
            for super::OrganizationsApiInnateEntitlements
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiInnateEntitlements,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_add_subdomain: value.allow_add_subdomain?,
                    allow_auto_accept_invites: value.allow_auto_accept_invites?,
                    cname_setup_allowed: value.cname_setup_allowed?,
                    custom_entitlements: value.custom_entitlements?,
                    mhs_certificate_count: value.mhs_certificate_count?,
                    partial_setup_allowed: value.partial_setup_allowed?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiInnateEntitlements>
            for OrganizationsApiInnateEntitlements
        {
            fn from(value: super::OrganizationsApiInnateEntitlements) -> Self {
                Self {
                    allow_add_subdomain: Ok(value.allow_add_subdomain),
                    allow_auto_accept_invites: Ok(value.allow_auto_accept_invites),
                    cname_setup_allowed: Ok(value.cname_setup_allowed),
                    custom_entitlements: Ok(value.custom_entitlements),
                    mhs_certificate_count: Ok(value.mhs_certificate_count),
                    partial_setup_allowed: Ok(value.partial_setup_allowed),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiMaxCountAllocation {
            type_: ::std::result::Result<
                super::OrganizationsApiMaxCountAllocationType,
                ::std::string::String,
            >,
            value: ::std::result::Result<i64, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiMaxCountAllocation {
            fn default() -> Self {
                Self {
                    type_: Err("no value supplied for type_".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl OrganizationsApiMaxCountAllocation {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiMaxCountAllocationType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiMaxCountAllocation>
            for super::OrganizationsApiMaxCountAllocation
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiMaxCountAllocation,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiMaxCountAllocation>
            for OrganizationsApiMaxCountAllocation
        {
            fn from(value: super::OrganizationsApiMaxCountAllocation) -> Self {
                Self {
                    type_: Ok(value.type_),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum OrganizationsApiMaxCountAllocationType {
        #[serde(rename = "max_count")]
        MaxCount,
    }

    impl ::std::fmt::Display for OrganizationsApiMaxCountAllocationType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::MaxCount => f.write_str("max_count"),
            }
        }
    }

    impl ::std::str::FromStr for OrganizationsApiMaxCountAllocationType {
        type Err = crate::organizations::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            match value {
                "max_count" => Ok(Self::MaxCount),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for OrganizationsApiMaxCountAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiMaxCountAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiMaxCountAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiMember {
            create_time: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            id: ::std::result::Result<super::OrganizationsApiMemberId, ::std::string::String>,
            meta: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            status:
                ::std::result::Result<super::OrganizationsApiMemberStatus, ::std::string::String>,
            update_time: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            user: ::std::result::Result<
                super::OrganizationsApiMemberSubjectUser,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiMember {
            fn default() -> Self {
                Self {
                    create_time: Err("no value supplied for create_time".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    meta: Err("no value supplied for meta".to_string()),
                    status: Err("no value supplied for status".to_string()),
                    update_time: Err("no value supplied for update_time".to_string()),
                    user: Err("no value supplied for user".to_string()),
                }
            }
        }

        impl OrganizationsApiMember {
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
                T: ::std::convert::TryInto<super::OrganizationsApiMemberId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn meta<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.meta = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for meta: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiMemberStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn update_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.update_time = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for update_time: {e}"));
                self
            }
            pub fn user<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiMemberSubjectUser>,
                T::Error: ::std::fmt::Display,
            {
                self.user = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for user: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiMember> for super::OrganizationsApiMember {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiMember,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    create_time: value.create_time?,
                    id: value.id?,
                    meta: value.meta?,
                    status: value.status?,
                    update_time: value.update_time?,
                    user: value.user?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiMember> for OrganizationsApiMember {
            fn from(value: super::OrganizationsApiMember) -> Self {
                Self {
                    create_time: Ok(value.create_time),
                    id: Ok(value.id),
                    meta: Ok(value.meta),
                    status: Ok(value.status),
                    update_time: Ok(value.update_time),
                    user: Ok(value.user),
                }
            }
        }

    ///Organization Member ID
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Organization Member ID",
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
    pub struct OrganizationsApiMemberId(::std::string::String);

    impl ::std::ops::Deref for OrganizationsApiMemberId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<OrganizationsApiMemberId> for ::std::string::String {
        fn from(value: OrganizationsApiMemberId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for OrganizationsApiMemberId {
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

    impl ::std::convert::TryFrom<&str> for OrganizationsApiMemberId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiMemberId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiMemberId {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for OrganizationsApiMemberId {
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
        pub struct OrganizationsApiMemberSubjectUser {
            email: ::std::result::Result<::std::string::String, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            two_factor_authentication_enabled: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiMemberSubjectUser {
            fn default() -> Self {
                Self {
                    email: Err("no value supplied for email".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    two_factor_authentication_enabled: Err(
                        "no value supplied for two_factor_authentication_enabled".to_string(),
                    ),
                }
            }
        }

        impl OrganizationsApiMemberSubjectUser {
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for email: {e}"));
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
            pub fn two_factor_authentication_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self . two_factor_authentication_enabled = value . try_into () . map_err (| e | format ! ("error converting supplied value for two_factor_authentication_enabled: {e}")) ;
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiMemberSubjectUser>
            for super::OrganizationsApiMemberSubjectUser
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiMemberSubjectUser,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    email: value.email?,
                    id: value.id?,
                    name: value.name?,
                    two_factor_authentication_enabled: value.two_factor_authentication_enabled?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiMemberSubjectUser>
            for OrganizationsApiMemberSubjectUser
        {
            fn from(value: super::OrganizationsApiMemberSubjectUser) -> Self {
                Self {
                    email: Ok(value.email),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    two_factor_authentication_enabled: Ok(value.two_factor_authentication_enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiMoveAccountResponse {
            account_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            destination_organization_id:
                ::std::result::Result<::std::string::String, ::std::string::String>,
            source_organization_id:
                ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiMoveAccountResponse {
            fn default() -> Self {
                Self {
                    account_id: Err("no value supplied for account_id".to_string()),
                    destination_organization_id: Err(
                        "no value supplied for destination_organization_id".to_string(),
                    ),
                    source_organization_id: Err(
                        "no value supplied for source_organization_id".to_string()
                    ),
                }
            }
        }

        impl OrganizationsApiMoveAccountResponse {
            pub fn account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.account_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account_id: {e}"));
                self
            }
            pub fn destination_organization_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.destination_organization_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for destination_organization_id: {e}")
                });
                self
            }
            pub fn source_organization_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.source_organization_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for source_organization_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiMoveAccountResponse>
            for super::OrganizationsApiMoveAccountResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiMoveAccountResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_id: value.account_id?,
                    destination_organization_id: value.destination_organization_id?,
                    source_organization_id: value.source_organization_id?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiMoveAccountResponse>
            for OrganizationsApiMoveAccountResponse
        {
            fn from(value: super::OrganizationsApiMoveAccountResponse) -> Self {
                Self {
                    account_id: Ok(value.account_id),
                    destination_organization_id: Ok(value.destination_organization_id),
                    source_organization_id: Ok(value.source_organization_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiNullAllocation {
            type_: ::std::result::Result<
                super::OrganizationsApiNullAllocationType,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiNullAllocation {
            fn default() -> Self {
                Self {
                    type_: Err("no value supplied for type_".to_string()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl OrganizationsApiNullAllocation {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiNullAllocationType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiNullAllocation>
            for super::OrganizationsApiNullAllocation
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiNullAllocation,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiNullAllocation>
            for OrganizationsApiNullAllocation
        {
            fn from(value: super::OrganizationsApiNullAllocation) -> Self {
                Self {
                    type_: Ok(value.type_),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum OrganizationsApiNullAllocationType {
        #[serde(rename = "")]
        X,
    }

    impl ::std::fmt::Display for OrganizationsApiNullAllocationType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X => f.write_str(""),
            }
        }
    }

    impl ::std::str::FromStr for OrganizationsApiNullAllocationType {
        type Err = crate::organizations::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            match value {
                "" => Ok(Self::X),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for OrganizationsApiNullAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for OrganizationsApiNullAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for OrganizationsApiNullAllocationType {
        type Error = crate::organizations::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::organizations::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiOrganizationFlags {
            account_creation: ::std::result::Result<::std::string::String, ::std::string::String>,
            account_deletion: ::std::result::Result<::std::string::String, ::std::string::String>,
            account_migration: ::std::result::Result<::std::string::String, ::std::string::String>,
            account_mobility: ::std::result::Result<::std::string::String, ::std::string::String>,
            sub_org_creation: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiOrganizationFlags {
            fn default() -> Self {
                Self {
                    account_creation: Err("no value supplied for account_creation".to_string()),
                    account_deletion: Err("no value supplied for account_deletion".to_string()),
                    account_migration: Err("no value supplied for account_migration".to_string()),
                    account_mobility: Err("no value supplied for account_mobility".to_string()),
                    sub_org_creation: Err("no value supplied for sub_org_creation".to_string()),
                }
            }
        }

        impl OrganizationsApiOrganizationFlags {
            pub fn account_creation<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.account_creation = value.try_into().map_err(|e| {
                    format!("error converting supplied value for account_creation: {e}")
                });
                self
            }
            pub fn account_deletion<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.account_deletion = value.try_into().map_err(|e| {
                    format!("error converting supplied value for account_deletion: {e}")
                });
                self
            }
            pub fn account_migration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.account_migration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for account_migration: {e}")
                });
                self
            }
            pub fn account_mobility<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.account_mobility = value.try_into().map_err(|e| {
                    format!("error converting supplied value for account_mobility: {e}")
                });
                self
            }
            pub fn sub_org_creation<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.sub_org_creation = value.try_into().map_err(|e| {
                    format!("error converting supplied value for sub_org_creation: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiOrganizationFlags>
            for super::OrganizationsApiOrganizationFlags
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiOrganizationFlags,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account_creation: value.account_creation?,
                    account_deletion: value.account_deletion?,
                    account_migration: value.account_migration?,
                    account_mobility: value.account_mobility?,
                    sub_org_creation: value.sub_org_creation?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiOrganizationFlags>
            for OrganizationsApiOrganizationFlags
        {
            fn from(value: super::OrganizationsApiOrganizationFlags) -> Self {
                Self {
                    account_creation: Ok(value.account_creation),
                    account_deletion: Ok(value.account_deletion),
                    account_migration: Ok(value.account_migration),
                    account_mobility: Ok(value.account_mobility),
                    sub_org_creation: Ok(value.sub_org_creation),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiOrganizationMeta {
            flags: ::std::result::Result<
                ::std::option::Option<super::OrganizationsApiOrganizationFlags>,
                ::std::string::String,
            >,
            managed_by: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            extra: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiOrganizationMeta {
            fn default() -> Self {
                Self {
                    flags: Ok(Default::default()),
                    managed_by: Ok(Default::default()),
                    extra: Err("no value supplied for extra".to_string()),
                }
            }
        }

        impl OrganizationsApiOrganizationMeta {
            pub fn flags<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::OrganizationsApiOrganizationFlags>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.flags = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for flags: {e}"));
                self
            }
            pub fn managed_by<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.managed_by = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for managed_by: {e}"));
                self
            }
            pub fn extra<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.extra = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for extra: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiOrganizationMeta>
            for super::OrganizationsApiOrganizationMeta
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiOrganizationMeta,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    flags: value.flags?,
                    managed_by: value.managed_by?,
                    extra: value.extra?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiOrganizationMeta>
            for OrganizationsApiOrganizationMeta
        {
            fn from(value: super::OrganizationsApiOrganizationMeta) -> Self {
                Self {
                    flags: Ok(value.flags),
                    managed_by: Ok(value.managed_by),
                    extra: Ok(value.extra),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiOrganizationParent {
            id: ::std::result::Result<super::OrganizationsApiOrganizationId, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiOrganizationParent {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl OrganizationsApiOrganizationParent {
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

        impl ::std::convert::TryFrom<OrganizationsApiOrganizationParent>
            for super::OrganizationsApiOrganizationParent
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiOrganizationParent,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiOrganizationParent>
            for OrganizationsApiOrganizationParent
        {
            fn from(value: super::OrganizationsApiOrganizationParent) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiPageTokenResultInfo {
            next_page_token: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            total_size: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiPageTokenResultInfo {
            fn default() -> Self {
                Self {
                    next_page_token: Ok(Default::default()),
                    total_size: Ok(Default::default()),
                }
            }
        }

        impl OrganizationsApiPageTokenResultInfo {
            pub fn next_page_token<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.next_page_token = value.try_into().map_err(|e| {
                    format!("error converting supplied value for next_page_token: {e}")
                });
                self
            }
            pub fn total_size<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_size = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_size: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiPageTokenResultInfo>
            for super::OrganizationsApiPageTokenResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiPageTokenResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    next_page_token: value.next_page_token?,
                    total_size: value.total_size?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiPageTokenResultInfo>
            for OrganizationsApiPageTokenResultInfo
        {
            fn from(value: super::OrganizationsApiPageTokenResultInfo) -> Self {
                Self {
                    next_page_token: Ok(value.next_page_token),
                    total_size: Ok(value.total_size),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiProfileResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::OrganizationsApiV4Message>,
                ::std::string::String,
            >,
            result: ::std::result::Result<super::OrganizationsApiProfile, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiProfileResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl OrganizationsApiProfileResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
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
                T: ::std::convert::TryInto<::std::vec::Vec<super::OrganizationsApiV4Message>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiProfile>,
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

        impl ::std::convert::TryFrom<OrganizationsApiProfileResponse>
            for super::OrganizationsApiProfileResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiProfileResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiProfileResponse>
            for OrganizationsApiProfileResponse
        {
            fn from(value: super::OrganizationsApiProfileResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiTenant {
            cdate: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            customer_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            edate: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            tenant_contacts: ::std::result::Result<
                super::OrganizationsApiTenantTenantContacts,
                ::std::string::String,
            >,
            tenant_labels: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            tenant_metadata: ::std::result::Result<
                super::OrganizationsApiTenantTenantMetadata,
                ::std::string::String,
            >,
            tenant_name: ::std::result::Result<::std::string::String, ::std::string::String>,
            tenant_network: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            tenant_status: ::std::result::Result<::std::string::String, ::std::string::String>,
            tenant_tag: ::std::result::Result<::std::string::String, ::std::string::String>,
            tenant_type: ::std::result::Result<::std::string::String, ::std::string::String>,
            tenant_units: ::std::result::Result<
                ::std::vec::Vec<super::OrganizationsApiTenantUnit>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiTenant {
            fn default() -> Self {
                Self {
                    cdate: Err("no value supplied for cdate".to_string()),
                    customer_id: Ok(Default::default()),
                    edate: Err("no value supplied for edate".to_string()),
                    tenant_contacts: Err("no value supplied for tenant_contacts".to_string()),
                    tenant_labels: Err("no value supplied for tenant_labels".to_string()),
                    tenant_metadata: Err("no value supplied for tenant_metadata".to_string()),
                    tenant_name: Err("no value supplied for tenant_name".to_string()),
                    tenant_network: Err("no value supplied for tenant_network".to_string()),
                    tenant_status: Err("no value supplied for tenant_status".to_string()),
                    tenant_tag: Err("no value supplied for tenant_tag".to_string()),
                    tenant_type: Err("no value supplied for tenant_type".to_string()),
                    tenant_units: Err("no value supplied for tenant_units".to_string()),
                }
            }
        }

        impl OrganizationsApiTenant {
            pub fn cdate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.cdate = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cdate: {e}"));
                self
            }
            pub fn customer_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.customer_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for customer_id: {e}"));
                self
            }
            pub fn edate<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.edate = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for edate: {e}"));
                self
            }
            pub fn tenant_contacts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiTenantTenantContacts>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_contacts = value.try_into().map_err(|e| {
                    format!("error converting supplied value for tenant_contacts: {e}")
                });
                self
            }
            pub fn tenant_labels<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_labels = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant_labels: {e}"));
                self
            }
            pub fn tenant_metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiTenantTenantMetadata>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_metadata = value.try_into().map_err(|e| {
                    format!("error converting supplied value for tenant_metadata: {e}")
                });
                self
            }
            pub fn tenant_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant_name: {e}"));
                self
            }
            pub fn tenant_network<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_network = value.try_into().map_err(|e| {
                    format!("error converting supplied value for tenant_network: {e}")
                });
                self
            }
            pub fn tenant_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant_status: {e}"));
                self
            }
            pub fn tenant_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant_tag: {e}"));
                self
            }
            pub fn tenant_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant_type: {e}"));
                self
            }
            pub fn tenant_units<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::OrganizationsApiTenantUnit>>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_units = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant_units: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiTenant> for super::OrganizationsApiTenant {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiTenant,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cdate: value.cdate?,
                    customer_id: value.customer_id?,
                    edate: value.edate?,
                    tenant_contacts: value.tenant_contacts?,
                    tenant_labels: value.tenant_labels?,
                    tenant_metadata: value.tenant_metadata?,
                    tenant_name: value.tenant_name?,
                    tenant_network: value.tenant_network?,
                    tenant_status: value.tenant_status?,
                    tenant_tag: value.tenant_tag?,
                    tenant_type: value.tenant_type?,
                    tenant_units: value.tenant_units?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiTenant> for OrganizationsApiTenant {
            fn from(value: super::OrganizationsApiTenant) -> Self {
                Self {
                    cdate: Ok(value.cdate),
                    customer_id: Ok(value.customer_id),
                    edate: Ok(value.edate),
                    tenant_contacts: Ok(value.tenant_contacts),
                    tenant_labels: Ok(value.tenant_labels),
                    tenant_metadata: Ok(value.tenant_metadata),
                    tenant_name: Ok(value.tenant_name),
                    tenant_network: Ok(value.tenant_network),
                    tenant_status: Ok(value.tenant_status),
                    tenant_tag: Ok(value.tenant_tag),
                    tenant_type: Ok(value.tenant_type),
                    tenant_units: Ok(value.tenant_units),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiTenantMembership {
            user_email: ::std::result::Result<::std::string::String, ::std::string::String>,
            user_name: ::std::result::Result<::std::string::String, ::std::string::String>,
            user_tag: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiTenantMembership {
            fn default() -> Self {
                Self {
                    user_email: Err("no value supplied for user_email".to_string()),
                    user_name: Err("no value supplied for user_name".to_string()),
                    user_tag: Err("no value supplied for user_tag".to_string()),
                }
            }
        }

        impl OrganizationsApiTenantMembership {
            pub fn user_email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.user_email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for user_email: {e}"));
                self
            }
            pub fn user_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.user_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for user_name: {e}"));
                self
            }
            pub fn user_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.user_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for user_tag: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiTenantMembership>
            for super::OrganizationsApiTenantMembership
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiTenantMembership,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    user_email: value.user_email?,
                    user_name: value.user_name?,
                    user_tag: value.user_tag?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiTenantMembership>
            for OrganizationsApiTenantMembership
        {
            fn from(value: super::OrganizationsApiTenantMembership) -> Self {
                Self {
                    user_email: Ok(value.user_email),
                    user_name: Ok(value.user_name),
                    user_tag: Ok(value.user_tag),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiTenantTenantContacts {
            email: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            website: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiTenantTenantContacts {
            fn default() -> Self {
                Self {
                    email: Ok(Default::default()),
                    website: Ok(Default::default()),
                }
            }
        }

        impl OrganizationsApiTenantTenantContacts {
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for email: {e}"));
                self
            }
            pub fn website<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.website = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for website: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiTenantTenantContacts>
            for super::OrganizationsApiTenantTenantContacts
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiTenantTenantContacts,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    email: value.email?,
                    website: value.website?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiTenantTenantContacts>
            for OrganizationsApiTenantTenantContacts
        {
            fn from(value: super::OrganizationsApiTenantTenantContacts) -> Self {
                Self {
                    email: Ok(value.email),
                    website: Ok(value.website),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiTenantTenantMetadata {
            dns: ::std::result::Result<
                ::std::option::Option<super::OrganizationsApiTenantTenantMetadataDns>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiTenantTenantMetadata {
            fn default() -> Self {
                Self {
                    dns: Ok(Default::default()),
                }
            }
        }

        impl OrganizationsApiTenantTenantMetadata {
            pub fn dns<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::OrganizationsApiTenantTenantMetadataDns>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.dns = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dns: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiTenantTenantMetadata>
            for super::OrganizationsApiTenantTenantMetadata
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiTenantTenantMetadata,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { dns: value.dns? })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiTenantTenantMetadata>
            for OrganizationsApiTenantTenantMetadata
        {
            fn from(value: super::OrganizationsApiTenantTenantMetadata) -> Self {
                Self { dns: Ok(value.dns) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiTenantTenantMetadataDns {
            ns_pool: ::std::result::Result<
                super::OrganizationsApiTenantTenantMetadataDnsNsPool,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiTenantTenantMetadataDns {
            fn default() -> Self {
                Self {
                    ns_pool: Err("no value supplied for ns_pool".to_string()),
                }
            }
        }

        impl OrganizationsApiTenantTenantMetadataDns {
            pub fn ns_pool<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::OrganizationsApiTenantTenantMetadataDnsNsPool>,
                T::Error: ::std::fmt::Display,
            {
                self.ns_pool = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ns_pool: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiTenantTenantMetadataDns>
            for super::OrganizationsApiTenantTenantMetadataDns
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiTenantTenantMetadataDns,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ns_pool: value.ns_pool?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiTenantTenantMetadataDns>
            for OrganizationsApiTenantTenantMetadataDns
        {
            fn from(value: super::OrganizationsApiTenantTenantMetadataDns) -> Self {
                Self {
                    ns_pool: Ok(value.ns_pool),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiTenantTenantMetadataDnsNsPool {
            primary: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            secondary: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for OrganizationsApiTenantTenantMetadataDnsNsPool {
            fn default() -> Self {
                Self {
                    primary: Ok(Default::default()),
                    secondary: Ok(Default::default()),
                }
            }
        }

        impl OrganizationsApiTenantTenantMetadataDnsNsPool {
            pub fn primary<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.primary = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for primary: {e}"));
                self
            }
            pub fn secondary<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.secondary = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secondary: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiTenantTenantMetadataDnsNsPool>
            for super::OrganizationsApiTenantTenantMetadataDnsNsPool
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiTenantTenantMetadataDnsNsPool,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    primary: value.primary?,
                    secondary: value.secondary?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiTenantTenantMetadataDnsNsPool>
            for OrganizationsApiTenantTenantMetadataDnsNsPool
        {
            fn from(value: super::OrganizationsApiTenantTenantMetadataDnsNsPool) -> Self {
                Self {
                    primary: Ok(value.primary),
                    secondary: Ok(value.secondary),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiTenantUnit {
            unit_memberships: ::std::result::Result<
                ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
                ::std::string::String,
            >,
            unit_metadata: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            unit_name: ::std::result::Result<::std::string::String, ::std::string::String>,
            unit_status: ::std::result::Result<::std::string::String, ::std::string::String>,
            unit_tag: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiTenantUnit {
            fn default() -> Self {
                Self {
                    unit_memberships: Err("no value supplied for unit_memberships".to_string()),
                    unit_metadata: Err("no value supplied for unit_metadata".to_string()),
                    unit_name: Err("no value supplied for unit_name".to_string()),
                    unit_status: Err("no value supplied for unit_status".to_string()),
                    unit_tag: Err("no value supplied for unit_tag".to_string()),
                }
            }
        }

        impl OrganizationsApiTenantUnit {
            pub fn unit_memberships<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.unit_memberships = value.try_into().map_err(|e| {
                    format!("error converting supplied value for unit_memberships: {e}")
                });
                self
            }
            pub fn unit_metadata<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.unit_metadata = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for unit_metadata: {e}"));
                self
            }
            pub fn unit_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.unit_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for unit_name: {e}"));
                self
            }
            pub fn unit_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.unit_status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for unit_status: {e}"));
                self
            }
            pub fn unit_tag<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.unit_tag = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for unit_tag: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<OrganizationsApiTenantUnit> for super::OrganizationsApiTenantUnit {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiTenantUnit,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    unit_memberships: value.unit_memberships?,
                    unit_metadata: value.unit_metadata?,
                    unit_name: value.unit_name?,
                    unit_status: value.unit_status?,
                    unit_tag: value.unit_tag?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiTenantUnit> for OrganizationsApiTenantUnit {
            fn from(value: super::OrganizationsApiTenantUnit) -> Self {
                Self {
                    unit_memberships: Ok(value.unit_memberships),
                    unit_metadata: Ok(value.unit_metadata),
                    unit_name: Ok(value.unit_name),
                    unit_status: Ok(value.unit_status),
                    unit_tag: Ok(value.unit_tag),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiV4ErrorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::OrganizationsApiV4Message>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::OrganizationsApiV4Message>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiV4ErrorResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl OrganizationsApiV4ErrorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::OrganizationsApiV4Message>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::OrganizationsApiV4Message>>,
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

        impl ::std::convert::TryFrom<OrganizationsApiV4ErrorResponse>
            for super::OrganizationsApiV4ErrorResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiV4ErrorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiV4ErrorResponse>
            for OrganizationsApiV4ErrorResponse
        {
            fn from(value: super::OrganizationsApiV4ErrorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct OrganizationsApiV4Message {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for OrganizationsApiV4Message {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl OrganizationsApiV4Message {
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

        impl ::std::convert::TryFrom<OrganizationsApiV4Message> for super::OrganizationsApiV4Message {
            type Error = super::error::ConversionError;
            fn try_from(
                value: OrganizationsApiV4Message,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::OrganizationsApiV4Message> for OrganizationsApiV4Message {
            fn from(value: super::OrganizationsApiV4Message) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }
