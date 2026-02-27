use crate::load::types::*;

    ///`LoadBalancingMonitorEditable`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "allow_insecure": {
    ///      "$ref": "#/components/schemas/load-balancing_allow_insecure"
    ///    },
    ///    "consecutive_down": {
    ///      "$ref": "#/components/schemas/load-balancing_consecutive_down"
    ///    },
    ///    "consecutive_up": {
    ///      "$ref": "#/components/schemas/load-balancing_consecutive_up"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/load-balancing_description"
    ///    },
    ///    "expected_body": {
    ///      "$ref": "#/components/schemas/load-balancing_expected_body"
    ///    },
    ///    "expected_codes": {
    ///      "$ref": "#/components/schemas/load-balancing_expected_codes"
    ///    },
    ///    "follow_redirects": {
    ///      "$ref": "#/components/schemas/load-balancing_follow_redirects"
    ///    },
    ///    "header": {
    ///      "$ref": "#/components/schemas/load-balancing_header"
    ///    },
    ///    "interval": {
    ///      "$ref": "#/components/schemas/load-balancing_interval"
    ///    },
    ///    "method": {
    ///      "$ref": "#/components/schemas/load-balancing_method"
    ///    },
    ///    "path": {
    ///      "$ref": "#/components/schemas/load-balancing_path"
    ///    },
    ///    "port": {
    ///      "$ref": "#/components/schemas/load-balancing_port"
    ///    },
    ///    "probe_zone": {
    ///      "$ref": "#/components/schemas/load-balancing_probe_zone"
    ///    },
    ///    "retries": {
    ///      "$ref": "#/components/schemas/load-balancing_retries"
    ///    },
    ///    "timeout": {
    ///      "$ref": "#/components/schemas/load-balancing_timeout"
    ///    },
    ///    "type": {
    ///      "$ref": "#/components/schemas/load-balancing_type"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorEditable {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allow_insecure: ::std::option::Option<LoadBalancingAllowInsecure>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_down: ::std::option::Option<LoadBalancingConsecutiveDown>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_up: ::std::option::Option<LoadBalancingConsecutiveUp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expected_body: ::std::option::Option<LoadBalancingExpectedBody>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expected_codes: ::std::option::Option<LoadBalancingExpectedCodes>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub follow_redirects: ::std::option::Option<LoadBalancingFollowRedirects>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub header: ::std::option::Option<LoadBalancingHeader>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub interval: ::std::option::Option<LoadBalancingInterval>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub method: ::std::option::Option<LoadBalancingMethod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub path: ::std::option::Option<LoadBalancingPath>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<LoadBalancingPort>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub probe_zone: ::std::option::Option<LoadBalancingProbeZone>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retries: ::std::option::Option<LoadBalancingRetries>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub timeout: ::std::option::Option<LoadBalancingTimeout>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<LoadBalancingType>,
    }

    impl ::std::default::Default for LoadBalancingMonitorEditable {
        fn default() -> Self {
            Self {
                allow_insecure: Default::default(),
                consecutive_down: Default::default(),
                consecutive_up: Default::default(),
                description: Default::default(),
                expected_body: Default::default(),
                expected_codes: Default::default(),
                follow_redirects: Default::default(),
                header: Default::default(),
                interval: Default::default(),
                method: Default::default(),
                path: Default::default(),
                port: Default::default(),
                probe_zone: Default::default(),
                retries: Default::default(),
                timeout: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl LoadBalancingMonitorEditable {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorEditable {
            Default::default()
        }
    }
