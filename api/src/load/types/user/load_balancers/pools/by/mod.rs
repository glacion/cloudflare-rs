use crate::load::types::*;

    ///`LoadBalancerPoolsPatchPoolBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "check_regions": {
    ///      "$ref": "#/components/schemas/load-balancing_check_regions"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-description"
    ///    },
    ///    "disabled_at": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-disabled_at"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/load-balancing_enabled"
    ///    },
    ///    "latitude": {
    ///      "$ref": "#/components/schemas/load-balancing_latitude"
    ///    },
    ///    "load_shedding": {
    ///      "$ref": "#/components/schemas/load-balancing_load_shedding"
    ///    },
    ///    "longitude": {
    ///      "$ref": "#/components/schemas/load-balancing_longitude"
    ///    },
    ///    "minimum_origins": {
    ///      "$ref": "#/components/schemas/load-balancing_minimum_origins"
    ///    },
    ///    "monitor": {
    ///      "$ref": "#/components/schemas/load-balancing_monitor_id"
    ///    },
    ///    "monitor_group": {
    ///      "$ref": "#/components/schemas/load-balancing_monitor_group_id"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/load-balancing_name"
    ///    },
    ///    "notification_email": {
    ///      "$ref": "#/components/schemas/load-balancing_notification_email"
    ///    },
    ///    "notification_filter": {
    ///      "$ref": "#/components/schemas/load-balancing_notification_filter"
    ///    },
    ///    "origin_steering": {
    ///      "$ref": "#/components/schemas/load-balancing_origin_steering"
    ///    },
    ///    "origins": {
    ///      "$ref": "#/components/schemas/load-balancing_origins"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancerPoolsPatchPoolBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub check_regions: ::std::option::Option<LoadBalancingCheckRegions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled_at: ::std::option::Option<LoadBalancingSchemasDisabledAt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub latitude: ::std::option::Option<LoadBalancingLatitude>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub load_shedding: ::std::option::Option<LoadBalancingLoadShedding>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub longitude: ::std::option::Option<LoadBalancingLongitude>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub minimum_origins: ::std::option::Option<LoadBalancingMinimumOrigins>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub monitor: ::std::option::Option<LoadBalancingMonitorId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub monitor_group: ::std::option::Option<LoadBalancingMonitorGroupId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<LoadBalancingName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notification_email: ::std::option::Option<LoadBalancingNotificationEmail>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notification_filter: ::std::option::Option<LoadBalancingNotificationFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origin_steering: ::std::option::Option<LoadBalancingOriginSteering>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origins: ::std::option::Option<LoadBalancingOrigins>,
    }

    impl ::std::default::Default for LoadBalancerPoolsPatchPoolBody {
        fn default() -> Self {
            Self {
                check_regions: Default::default(),
                description: Default::default(),
                disabled_at: Default::default(),
                enabled: Default::default(),
                latitude: Default::default(),
                load_shedding: Default::default(),
                longitude: Default::default(),
                minimum_origins: Default::default(),
                monitor: Default::default(),
                monitor_group: Default::default(),
                name: Default::default(),
                notification_email: Default::default(),
                notification_filter: Default::default(),
                origin_steering: Default::default(),
                origins: Default::default(),
            }
        }
    }

    impl LoadBalancerPoolsPatchPoolBody {
        pub fn builder() -> crate::load::builder::LoadBalancerPoolsPatchPoolBody {
            Default::default()
        }
    }

    ///`LoadBalancerPoolsUpdatePoolBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name",
    ///    "origins"
    ///  ],
    ///  "properties": {
    ///    "check_regions": {
    ///      "$ref": "#/components/schemas/load-balancing_check_regions"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-description"
    ///    },
    ///    "disabled_at": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-disabled_at"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/load-balancing_enabled"
    ///    },
    ///    "latitude": {
    ///      "$ref": "#/components/schemas/load-balancing_latitude"
    ///    },
    ///    "load_shedding": {
    ///      "$ref": "#/components/schemas/load-balancing_load_shedding"
    ///    },
    ///    "longitude": {
    ///      "$ref": "#/components/schemas/load-balancing_longitude"
    ///    },
    ///    "minimum_origins": {
    ///      "$ref": "#/components/schemas/load-balancing_minimum_origins"
    ///    },
    ///    "monitor": {
    ///      "$ref": "#/components/schemas/load-balancing_monitor_id"
    ///    },
    ///    "monitor_group": {
    ///      "$ref": "#/components/schemas/load-balancing_monitor_group_id"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/load-balancing_name"
    ///    },
    ///    "networks": {
    ///      "$ref": "#/components/schemas/load-balancing_networks"
    ///    },
    ///    "notification_email": {
    ///      "$ref": "#/components/schemas/load-balancing_notification_email"
    ///    },
    ///    "notification_filter": {
    ///      "$ref": "#/components/schemas/load-balancing_notification_filter"
    ///    },
    ///    "origin_steering": {
    ///      "$ref": "#/components/schemas/load-balancing_origin_steering"
    ///    },
    ///    "origins": {
    ///      "$ref": "#/components/schemas/load-balancing_origins"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancerPoolsUpdatePoolBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub check_regions: ::std::option::Option<LoadBalancingCheckRegions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled_at: ::std::option::Option<LoadBalancingSchemasDisabledAt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub latitude: ::std::option::Option<LoadBalancingLatitude>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub load_shedding: ::std::option::Option<LoadBalancingLoadShedding>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub longitude: ::std::option::Option<LoadBalancingLongitude>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub minimum_origins: ::std::option::Option<LoadBalancingMinimumOrigins>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub monitor: ::std::option::Option<LoadBalancingMonitorId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub monitor_group: ::std::option::Option<LoadBalancingMonitorGroupId>,
        pub name: LoadBalancingName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub networks: ::std::option::Option<LoadBalancingNetworks>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notification_email: ::std::option::Option<LoadBalancingNotificationEmail>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notification_filter: ::std::option::Option<LoadBalancingNotificationFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origin_steering: ::std::option::Option<LoadBalancingOriginSteering>,
        pub origins: LoadBalancingOrigins,
    }

    impl LoadBalancerPoolsUpdatePoolBody {
        pub fn builder() -> crate::load::builder::LoadBalancerPoolsUpdatePoolBody {
            Default::default()
        }
    }
